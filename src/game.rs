//! The page you are on, the descent you are in, and what your clicks mean.
use crate::{battle, kit::*, life, notes, pages, paint::*, show::{Show, hero_sheet, wear}, sound::{Mood, voice}, village::{self, Place}};
use nights_rules::{Event, *};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, io::ErrorKind, path::{Path, PathBuf}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Resume,
    Heroes,
    Hero(usize),
    /// The garden of every blood you have spared, and who walks out of it with you.
    Grove,
    /// Three lives of every winter, in stone.
    Stones,
    /// On to the stones of other winters.
    Leaf,
    With(Blood),
    Colder,
    Begin,
    /// You have read this line of Mina's notebook.
    Learn(u8),
    /// The story and the whole notebook once more.
    Again,
    Home,
    Quit,
    Open(Menu),
    Close,
    Sound,
    Music,
    Shake,
    Full,
    Walk(Hex),
    Aim(usize),
    Use(usize, Hex),
    No(&'static str),
    End,
    Finish,
    Spare(usize),
    Next,
    Boon(usize),
    /// The story has been told often enough.
    Skip,
    Place(Place),
    /// Face to face with somebody in the village, and what you say.
    Talk(Folk),
    Answer(usize),
    Chest(usize),
    SendCub,
    TakeParts,
    Pick(u32),
    Send(usize),
    WalkWith(Option<u32>),
    Free(u32),
    Pet(u32),
    Sleep,
    Buy(usize),
    Sell(usize),
    SellPart(Gift),
    Wear(usize),
    Unwear(usize),
    Build(House),
    Forge(Gift),
    Forged(usize),
    Deliver(usize),
    /// A way down from the village, back up before the first step, and the next stop on it.
    Trip(usize),
    Turn,
    Stop(usize),
    GoHome,
    Proceed,
    Meet(Option<usize>),
    Fire(usize),
    Tale(usize),
    Relic(usize),
    /// A parent for tonight's child; the first one gives the body.
    Mother(u32),
    Father(u32),
    /// The chosen two have their child. `None` asks what becomes of it once it is born.
    Mate(Option<Fate>),
    /// The young one walks with you.
    Take(u32),
    Leave,
}
/// What becomes of tonight's child.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fate {
    With,
    Home,
    Pack,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu {
    Talk(Folk),
    Bag,
    House(House),
    /// The page about one of them.
    Life(u32),
    Pause,
    Help,
    /// Starting over buries the descent you are in.
    Bury,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    /// How it all begins, picture by picture.
    Story(usize),
    /// Everybody has come to the stairs to see you off.
    Farewell(usize),
    Heroes,
    Grove,
    Stones,
    Run,
}

const VERSION: u32 = 13;
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    version: u32,
    pub sound: bool,
    pub music: bool,
    pub full: bool,
    /// The picture never shakes.
    pub still: bool,
    pub wins: u32,
    /// The farthest night you have seen.
    pub best: i32,
    pub hero: usize,
    /// Every blood you have ever spared.
    pub grove: Vec<Blood>,
    /// The three best lives of every winter, the oldest first.
    pub stones: Vec<Stone>,
    /// Who sets out with you next time.
    pub with: Option<Blood>,
    /// How cold the next descent is, and how cold it can get.
    pub cold: usize,
    pub coldest: usize,
    /// Lines of Mina's notebook you know, a bit for each `notes::Key`.
    pub learnt: u64,
    /// Heroes who have had their opening scene.
    pub opened: [bool; 3],
    /// You know how it all began and who saw you off. The other number: pages of the diary.
    pub begun: bool,
    pub pages: usize,
    /// What people at home remember of earlier winters.
    pub past: Past,
    pub run: Option<Run>,
}
impl Default for Save {
    fn default() -> Self {
        Self { version: VERSION, sound: true, music: true, full: false, still: false, wins: 0, best: 0, hero: 0, grove: vec![], stones: vec![], with: None, cold: 0, coldest: 0, learnt: 0, opened: [false; 3], begun: false, pages: 0, past: default(), run: None }
    }
}
/// Next to the saves of older versions, under its own name.
fn location() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
        .join("dipkok/nights-13.json")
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
            s.run = serde_json::from_value(run).ok().filter(Run::sound);
            serde_json::Result::Ok((lost && s.run.is_none() || s.version != VERSION, s))
        };
        let (bad, s) = parse().ok().filter(|s| s.1.version == VERSION).unwrap_or((true, Self::default()));
        if bad {
            // Never write over something we could not read. Settings and wins stay when only the descent is broken.
            let aside = (1..).map(|n| path.with_extension(format!("unread-{n}.json"))).find(|p| !p.exists()).unwrap();
            eprintln!("Can't read {}. Kept as {}.", path.display(), aside.display());
            std::fs::rename(path, aside)?;
            s.store(path);
        }
        Ok(s)
    }
    /// What 12.x, 11.x, 10.x or 9.x left: settings, dawns, the Grove. Their descents follow other rules and stay in their own file.
    fn older(path: &Path) -> Self {
        let mut s = Self::default();
        let Some(v) = ["nights-12.json", "nights-11.json", "nights-10.json", "nights-9.json"].iter().find_map(|n| serde_json::from_slice::<serde_json::Value>(&std::fs::read(path.with_file_name(n)).ok()?).ok()) else { return s };
        s.grove = serde_json::from_value(v["grove"].clone()).unwrap_or_default();
        let flag = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        (s.sound, s.music, s.full) = (flag("sound", true), flag("music", true), flag("full", false));
        s.pages = v["pages"].as_u64().unwrap_or(0) as usize;
        s.wins = v["wins"].as_u64().unwrap_or(0) as u32;
        s.hero = v["hero"].as_u64().unwrap_or(0).min(2) as usize;
        // Whoever has seen a dawn already may go colder.
        s.coldest = (v["coldest"].as_u64().unwrap_or(0) as usize).max((s.wins > 0) as usize).min(COLD.len());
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

/// Everything the board needs to know about the coming night, worked out once per change.
#[derive(Default)]
pub struct Omen {
    pub loss: i32,
    pub fire: i32,
    pub dead: bool,
    pub drain: i32,
    /// The goal will be reached before the night is over.
    pub done: bool,
    /// What each hunter will take from you, and from the fire.
    pub blows: HashMap<u32, i32>,
    pub burns: HashMap<u32, i32>,
    /// What each hunter will lose to its friends.
    pub hurt: HashMap<u32, i32>,
    /// Whose blows will land on somebody, or on a stone.
    pub hits: HashSet<u32>,
    /// Stones that will break.
    pub breaks: Vec<Hex>,
    /// Where you will stand afterwards.
    pub at: Option<Hex>,
    /// Who will eat a hare, and whether it grows.
    pub meals: Vec<(u32, bool)>,
    /// Who throws itself in front of you.
    pub brave: Option<u32>,
    /// The board as it will be at your next turn.
    pub after: Option<Box<Fight>>,
}
impl Omen {
    pub fn read(f: &Fight) -> Self {
        let c = f.forecast();
        let mut o = Self { loss: c.loss, fire: c.fire_loss, dead: c.after.over == Some(Outcome::Dead), done: c.after.over == Some(Outcome::Goal), ..default() };
        o.at = Some(c.after.at).filter(|&h| h != f.at);
        let mut by: Option<u32> = None;
        for e in c.events {
            let struck = match e {
                Event::Hurt(Who::Unit(id), ..) | Event::Shove(Who::Unit(id), ..) | Event::Daze(id) => by.filter(|&b| b != id),
                Event::Eat(id, ..) => Some(id),
                Event::Hurt(..) | Event::Shove(..) | Event::Drain(_) | Event::Break(_) => by,
                _ => None,
            };
            o.hits.extend(struck);
            match e {
                Event::Strike(Who::Unit(id), ..) | Event::Cast(Who::Unit(id), ..) | Event::Great(id, _) => by = Some(id),
                Event::Poison(_) | Event::Dark(_) | Event::Burst(_) | Event::Swallow(_) | Event::Gust(_) | Event::Herd(..) | Event::Turf(..) | Event::Roar(_) => by = None,
                Event::Drain(n) => o.drain += n,
                Event::Shield(id, _) => o.brave = Some(id),
                Event::Break(h) => o.breaks.push(h),
                Event::Eat(id, _, grew) => o.meals.push((id, grew)),
                Event::Hurt(Who::Unit(id), n) => *o.hurt.entry(id).or_default() += n,
                Event::Hurt(who, n) => {
                    if let Some(id) = by {
                        *if who == Who::Hero { &mut o.blows } else { &mut o.burns }.entry(id).or_default() += n;
                    }
                }
                _ => {}
            }
        }
        o.after = Some(Box::new(c.after));
        o
    }
}

/// How long the cursor rests on "End turn" before tomorrow shows.
pub const REST_ON: f32 = 0.35;
/// Places on the bar from here on belong to your beasts, not to skills.
pub const BEAST: usize = 5;
/// And from here on to what is in your pockets.
pub const TOOL: usize = 10;
pub fn beast(f: &Fight, i: usize) -> Option<&Unit> {
    f.units.iter().filter(|u| u.friend).nth(i.checked_sub(BEAST)?)
}
/// What using place `i` of the bar on `h` means.
fn deed(f: &Fight, i: usize, h: Hex) -> Act {
    if i >= TOOL { return Act::Tool(i - TOOL, h); }
    beast(f, i).map_or(Act::Use(i, h), |u| Act::Send(u.id(), h))
}
/// Hexes that place `i` of the bar can be used on.
pub fn spots(f: &Fight, i: usize) -> Vec<Hex> {
    if i >= TOOL { return f.throws(i - TOOL); }
    beast(f, i).map_or_else(|| f.targets(i), |u| f.sends(u.id()))
}

pub struct Plan {
    pub act: Act,
    pub after: Fight,
    pub omen: Omen,
}

pub struct Game {
    pub save: Save,
    pub page: Page,
    pub menu: Option<Menu>,
    pub show: Option<Show>,
    pub aim: Option<usize>,
    pub omen: Omen,
    /// Where Mina would step to.
    pub clear: Option<Hex>,
    /// The line of her notebook that is up, and since when.
    pub noted: (Option<u8>, f32),
    /// What the action under the cursor would lead to.
    pub plan: Option<Plan>,
    /// Seconds on this page or stage.
    pub t: f32,
    pub now: f32,
    /// 1 right after a change of scene, then down to 0.
    pub veil: f32,
    pub refusal: Option<(&'static str, f32)>,
    pub sounds: Vec<&'static str>,
    /// Sounds of the board, each with its own loudness and speed.
    pub cues: Vec<crate::show::Cue>,
    pub hot: Option<Cmd>,
    /// A new scene is up: paintings of the last pack can go.
    fresh: bool,
    /// How long a question has been on the page. A click meant for the board must not answer it.
    pub asked: f32,
    /// The parents you have chosen tonight.
    pub pair: (Option<u32>, Option<u32>),
    pub fate: Option<Fate>,
    /// Where you are in the village, and the beast you are thinking about there.
    pub place: Place,
    pub pick: Option<u32>,
    /// Where the Grove leads back to: the winter you are in, or the choice of a hero.
    pub way_out: Cmd,
    /// Which stones you are looking at, the youngest first.
    pub leaf: usize,
    /// Whom you petted last, and when.
    pub petted: Option<(u32, f32)>,
    /// Seconds since somebody began to say this: a line and who says it.
    pub said: (Option<(u32, usize)>, f32),
    /// Everybody who walks about in it.
    pub town: crate::town::Town,
    /// What somebody said to your answer, and what it brought. How long ago they began to speak.
    pub reply: Option<(String, String)>,
    pub spoke: f32,
    /// Seconds the cursor has rested on "End turn", or a key has been held to see tomorrow.
    pub peek: f32,
    /// The cursor still lies on End turn from the last press. It has to come back to ask for the preview.
    left: bool,
    /// Where you clicked last. Until the mouse has left that spot it means nothing new.
    pressed: Option<Vec2>,
    /// A click or an end of turn that came a moment before the board was ready, and how long ago.
    early: Option<(Vec2, bool, f32)>,
    /// The last save did not reach the disk.
    pub unsaved: bool,
    /// You want to leave.
    pub quit: bool,
    /// Where the eye leans, a little behind the cursor.
    lean: Vec2,
    path: PathBuf,
}
impl Game {
    pub fn load() -> Self {
        Self::open(location())
    }
    pub fn open(path: PathBuf) -> Self {
        let (save, path) = match Save::load(&path) {
            Ok(s) => (s, path),
            // Play on, but beside the file that is in the way.
            Err(_) => (Save::default(), path.with_extension("new.json")),
        };
        Self {
            asked: 0., early: None, pair: (None, None), fate: None, place: Place::Village, pick: None, town: default(), reply: None, spoke: 0., way_out: Cmd::Heroes, leaf: 0, petted: None, said: (None, 0.), peek: 0., left: false, pressed: None, unsaved: false, quit: false, lean: Vec2::ZERO, save, page: Page::Title, menu: None, show: None, aim: None, omen: default(), clear: None, noted: (None, 0.), plan: None, t: 0., now: 0., veil: 1., refusal: None,
            sounds: vec![], cues: vec![], hot: None, fresh: false, path,
        }
    }
    pub fn run(&self) -> Option<&Run> {
        self.save.run.as_ref()
    }
    pub fn fight(&self) -> Option<&Fight> {
        self.run()?.fight()
    }
    /// The board waits for you.
    pub fn idle(&self) -> bool {
        self.page == Page::Run && self.fight().is_some_and(|f| f.over.is_none()) && self.show.as_ref().is_some_and(|s| !s.busy())
    }
    fn go(&mut self, page: Page) {
        self.page = page;
        self.menu = None;
        self.scene();
    }
    /// A new page or a new stage of the descent.
    fn scene(&mut self) {
        self.t = 0.;
        self.place = Place::Village;
        self.veil = 1.;
        self.aim = None;
        self.plan = None;
        self.pair = (None, None);
        self.show = self.fight().map(Show::new);
        self.fresh = self.page == Page::Run;
        if let Some(r) = self.save.run.as_ref().filter(|r| self.page == Page::Run && matches!(r.stage, Stage::Home)) { self.town.enter(r) }
        self.foresee();
    }
    fn foresee(&mut self) {
        self.omen = self.fight().map(Omen::read).unwrap_or_default();
        self.plan = None;
        self.clear = self.fight().filter(|_| notes::Key::Step.new(self)).and_then(notes::way_out);
    }
    fn store(&mut self) {
        self.unsaved = !self.save.store(&self.path);
    }
    /// There is a winter to go on with.
    fn alive(&self) -> bool {
        self.run().is_some_and(|r| !matches!(r.stage, Stage::End(_)))
    }
    /// Down the stairs, for good.
    fn set_off(&mut self) {
        self.save.begun = true;
        self.store();
        self.go(Page::Run)
    }
    fn act(&mut self, a: Act) {
        let known = notes::learnt_by(self, a);
        let Some(run) = &mut self.save.run else { return };
        match run.act(a) {
            Ok(events) => {
                if let (Some(s), Some(f)) = (&mut self.show, run.fight()) {
                    s.play(events, a == Act::End, f);
                }
                // Blood you spare is yours for good, even if you start over right now.
                self.save.grove.clone_from(&run.grove);
                self.save.learnt |= known;
                self.aim = None;
                self.foresee();
                self.store();
            }
            Err(why) => self.refuse(why),
        }
    }
    fn refuse(&mut self, why: &'static str) {
        self.refusal = Some((why, 0.));
        self.sounds.push("no");
    }
    /// One of your own at home, or one of the family scene, answers you.
    fn cry(&mut self, id: u32, m: Mood) {
        let Some(run) = &self.save.run else { return };
        let dusk = if let Stage::Dusk(d) = &run.stage { &d.grown[..] } else { &[] };
        let h = run.home.den.iter().map(|k| &k.h).chain(dusk.iter().map(|g| &g.1)).chain(&run.pack).find(|h| h.id == id);
        let said = h.map(|h| voice(h, m));
        self.cues.extend(said.map(|(name, speed)| (name, 0.45, speed)));
    }
    fn advance(&mut self, step: impl FnOnce(&mut Run)) {
        if let Some(run) = &mut self.save.run {
            step(run);
            self.save.best = self.save.best.max(run.night);
            if matches!(run.stage, Stage::End(_)) { self.save.stones.extend(run.stones()) }
            if matches!(run.stage, Stage::End(true)) {
                self.save.wins += 1;
                self.save.coldest = self.save.coldest.max((run.cold + 1).min(COLD.len()));
            }
            self.save.pages = self.save.pages.max(run.pages);
            self.save.grove.clone_from(&run.grove);
        }
        self.scene();
        self.store();
    }
    /// Something small on the page you are on: it changes, but the page stays.
    fn tend(&mut self, sound: &'static str, step: impl FnOnce(&mut Run)) {
        if let Some(run) = &mut self.save.run {
            step(run);
            self.save.grove.clone_from(&run.grove);
        }
        self.sounds.push(sound);
        self.store();
    }
    /// The winter goes, what people know of you stays.
    fn part(&mut self) {
        let Some(mut run) = self.save.run.take() else { return };
        if !matches!(run.stage, Stage::End(_)) { run.remember() }
        self.save.past = run.folk.past;
    }
    pub fn command(&mut self, c: Cmd) {
        self.sounds.extend(match c {
            Cmd::Walk(_) | Cmd::Use(..) | Cmd::No(_) => None,
            Cmd::Place(Place::Village) => Some("shut"),
            Cmd::Place(Place::Den | Place::Market | Place::Forge) => Some("door"),
            Cmd::Place(_) | Cmd::Open(Menu::Help | Menu::House(_)) => Some("paper"),
            Cmd::Next if matches!(self.page, Page::Story(_) | Page::Farewell(_)) => Some("paper"),
            Cmd::Learn(_) | Cmd::Again => Some("paper"),
            Cmd::Open(Menu::Bag) => Some("wear"),
            Cmd::Trip(_) | Cmd::Stop(_) | Cmd::Turn | Cmd::GoHome => Some("leave"),
            _ => Some("sec"),
        });
        match c {
            Cmd::Heroes if self.menu.is_none() && !matches!(self.page, Page::Grove) && self.alive() => self.menu = Some(Menu::Bury),
            Cmd::Resume | Cmd::Heroes if !self.save.begun && !matches!(self.page, Page::Grove | Page::Heroes) => {
                self.way_out = c;
                self.go(Page::Story(0))
            }
            Cmd::Resume => self.go(Page::Run),
            Cmd::Heroes => self.go(Page::Heroes),
            // The story leads to where you were going when it began.
            Cmd::Skip if matches!(self.page, Page::Story(_)) => match self.way_out {
                Cmd::Heroes => self.go(Page::Heroes),
                Cmd::Resume if self.run().is_some_and(|r| r.valleys == 0) => self.go(Page::Farewell(0)),
                Cmd::Resume => self.set_off(),
                _ => self.go(Page::Title),
            },
            Cmd::Skip => self.set_off(),
            Cmd::Learn(k) => {
                self.save.learnt |= 1 << k;
                self.store();
            }
            Cmd::Again => {
                self.save.learnt = 0;
                self.menu = None;
                if self.page == Page::Title {
                    self.way_out = Cmd::Home;
                    self.go(Page::Story(0));
                }
                self.store();
            }
            Cmd::Hero(i) => {
                self.save.hero = i;
                self.t = 0.;
            }
            Cmd::Grove => {
                // From the stones you come back to where you first came from.
                if self.page != Page::Stones { self.way_out = if self.page == Page::Run { Cmd::Resume } else { Cmd::Heroes } }
                self.go(Page::Grove)
            }
            Cmd::Stones => {
                self.leaf = 0;
                self.go(Page::Stones)
            }
            Cmd::Leaf => self.leaf = (self.leaf + 1) % self.save.stones.len().div_ceil(life::GROUND.len()).max(1),
            Cmd::With(b) => self.save.with = if self.save.with == Some(b) { None } else { Some(b) },
            Cmd::Colder => self.save.cold = (self.save.cold + 1) % (self.save.coldest + 1),
            Cmd::Begin => {
                self.part();
                let class = [Class::Lal, Class::Boran, Class::Saye][self.save.hero.min(2)];
                // NIGHTS_SEED: the same winter again, for comparing pictures.
                let seed = std::env::var("NIGHTS_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64));
                let s = &mut self.save;
                let with = s.with.filter(|b| s.grove.contains(b));
                let mut run = Run::set_out(class, seed, s.grove.clone(), with, s.cold.min(s.coldest));
                run.pages = s.pages;
                run.folk.past = s.past.clone();
                if (!std::mem::replace(&mut s.opened[class as usize], true) || !s.begun) && run.cold == 0 {
                    run.open();
                }
                s.run = Some(run);
                self.store();
                self.go(if self.save.begun { Page::Run } else { Page::Farewell(0) });
            }
            Cmd::Home => {
                if self.run().is_some_and(|r| matches!(r.stage, Stage::End(_))) {
                    self.part();
                }
                self.store();
                self.go(Page::Title)
            }
            Cmd::Quit => {
                self.store();
                self.quit = true;
            }
            Cmd::Open(m) => self.menu = Some(m),
            Cmd::Close => self.menu = None,
            Cmd::Sound | Cmd::Music | Cmd::Shake | Cmd::Full => {
                let s = &mut self.save;
                *match c {
                    Cmd::Sound => &mut s.sound,
                    Cmd::Music => &mut s.music,
                    Cmd::Shake => &mut s.still,
                    _ => &mut s.full,
                } ^= true;
                self.store()
            }
            Cmd::Walk(h) => self.act(Act::Walk(h)),
            Cmd::Aim(i) => {
                let Some(f) = self.fight() else { return };
                if i >= TOOL {
                    let spots = spots(f, i);
                    return match f.hero.tools.get(i - TOOL) {
                        None => {}
                        _ if spots.is_empty() => self.refuse("Nobody in reach."),
                        Some(t) if !t.thrown() => self.act(Act::Tool(i - TOOL, spots[0])),
                        _ => self.aim = if self.aim == Some(i) { None } else { Some(i) },
                    };
                }
                if let Some(u) = beast(f, i) {
                    return match () {
                        _ if u.dazed => self.refuse("It is stunned."),
                        _ if u.sent => self.refuse("It has had its go."),
                        _ if f.ap < 1 => self.refuse("Not enough action points."),
                        _ => self.aim = if self.aim == Some(i) { None } else { Some(i) },
                    };
                }
                let Some(s) = f.skills().get(i).map(|k| k.skill) else { return };
                if !f.ready(i) {
                    return self.refuse(if f.rest[i] > 0 { "Not recovered yet." } else { "Not enough action points." });
                }
                let spots = f.targets(i);
                match s {
                    _ if spots.is_empty() => self.refuse(if s == Skill::Heave { "Nobody beside you has room behind you." } else { "Nobody in reach." }),
                    Skill::Quake => self.act(Act::Use(i, spots[0])),
                    _ => self.aim = if self.aim == Some(i) { None } else { Some(i) },
                }
            }
            Cmd::Use(i, h) => {
                let Some(a) = self.fight().map(|f| deed(f, i, h)) else { return };
                self.act(a)
            }
            Cmd::No(why) => self.refuse(why),
            Cmd::End => self.act(Act::End),
            Cmd::Finish => self.act(Act::Finish),
            Cmd::Spare(i) => self.act(Act::Spare(i)),
            Cmd::Next if let Page::Story(i) = self.page => {
                if i + 1 < STORY.len() { self.go(Page::Story(i + 1)) } else { self.command(Cmd::Skip) }
                if self.page == Page::Story(1) { self.cues.push(("long-bell", 0.5, 1.)) }
            }
            Cmd::Next if let Page::Farewell(i) = self.page => {
                if i < FAREWELL.len() { (self.page, self.t) = (Page::Farewell(i + 1), 0.) } else { self.command(Cmd::Skip) }
            }
            Cmd::Next => match self.run().map(|r| &r.stage) {
                Some(Stage::Page(_)) => self.advance(Run::proceed),
                // A click goes to the next moment of the family scene.
                Some(Stage::Dusk(d)) if self.t < pages::dusk_length(d) => self.t = pages::next_beat(d, self.t),
                _ => {}
            },
            Cmd::Boon(i) => {
                self.sounds.push("seviye");
                self.advance(|r| r.choose_boon(i))
            }
            Cmd::Place(at) => {
                (self.place, self.t, self.pick, self.menu) = (at, 0., None, None);
                let host = match at { Place::Den => Some(Folk::Bly), Place::Market => Some(Folk::Tamsin), Place::Forge => Some(Folk::Orrin), _ => None };
                if let (Some(r), Some(f)) = (&mut self.save.run, host) { r.hear(f) }
                self.veil = 0.5;
                // Somebody is always glad that you came.
                let near = self.run().map_or(vec![], |r| r.home.den.iter().map(|k| k.h.id).chain(r.pack.iter().map(|h| h.id)).collect::<Vec<_>>());
                if at == Place::Den && !near.is_empty() { self.cry(near[self.now as usize % near.len()], Mood::Happy) }
            }
            Cmd::Talk(f) => {
                (self.menu, self.reply, self.spoke, self.t) = (Some(Menu::Talk(f)), None, 0., 0.);
                if let Some(r) = &mut self.save.run { r.hear(f) }
            }
            Cmd::Answer(i) => {
                let Some(Menu::Talk(f)) = self.menu else { return };
                let Some((_, gives, back)) = self.run().and_then(|r| r.scene(f)).and_then(|s| s.ways.into_iter().nth(i)) else { return };
                self.tend("yeni", |r| r.answer(f, i));
                (self.reply, self.spoke) = (Some((back.into(), gives.text(f))), 0.);
            }
            Cmd::Chest(i) => {
                self.tend("yeni", |r| r.unpack_chest(i));
                self.menu = None;
            }
            Cmd::SendCub => {
                self.tend("yelp", Run::send_cub);
                self.menu = None;
            }
            Cmd::TakeParts => {
                self.tend("coin", Run::take_leftover);
                self.menu = None;
            }
            Cmd::Pick(id) => {
                self.cry(id, Mood::Happy);
                self.pick = Some(id)
            }
            Cmd::Send(e) => {
                let id = self.run().and_then(|r| village::picked(self, r));
                self.pick = None;
                self.tend("step", |r| if let Some(id) = id { r.dispatch(id, e) });
            }
            Cmd::WalkWith(id) => {
                if let Some(id) = id { self.cry(id, Mood::Happy) }
                self.tend("wear", |r| r.walk_with(id))
            }
            Cmd::Free(id) if self.run().and_then(Run::minas).is_some_and(|h| h.id == id) => self.refuse("It walks once round the village and lies down again."),
            Cmd::Free(id) => {
                self.cry(id, Mood::Call);
                self.tend("shut", |r| r.free(id));
                self.menu = None;
            }
            Cmd::Pet(id) => {
                self.petted = Some((id, self.now));
                self.cry(id, Mood::Happy);
                self.tend("wear", |r| { r.pet(id); })
            }
            Cmd::Sleep => {
                self.sounds.push("birds");
                self.advance(Run::sleep)
            }
            Cmd::Buy(i) => {
                let done = self.save.run.as_mut().is_some_and(|r| r.buy(i));
                if done { self.tend("coin", |_| {}) } else { self.refuse(if self.run().is_some_and(Run::crammed) { "No room left." } else { "Not enough amber." }) }
            }
            Cmd::Sell(i) => self.tend("coin", |r| r.sell(i)),
            Cmd::SellPart(g) => self.tend("coin", |r| r.sell_part(g)),
            Cmd::Wear(i) => self.tend("wear", |r| r.wear(i)),
            Cmd::Unwear(i) => self.tend("sec", |r| r.unwear(i)),
            Cmd::Build(h) => {
                if h == House::Tower { self.cues.push(("long-bell", 0.5, 1.)) }
                self.tend("build", |r| { r.build(h); });
                (self.menu, self.place) = (None, Place::Village);
                self.town.build(h);
            }
            Cmd::Forge(g) => {
                self.tend("anvil", |r| { r.forge(g); });
                self.t = 0.;
            }
            Cmd::Forged(i) => {
                self.tend("seviye", |r| r.choose_forged(i));
                self.menu = Some(Menu::Bag);
            }
            Cmd::Deliver(i) => {
                let was = self.run().map(|r| r.folk.trust);
                self.tend("coin", |r| { r.deliver(i); });
                if let Some(Menu::Talk(f)) = self.menu {
                    let more = self.run().map(|r| r.folk.trust) != was;
                    (self.reply, self.spoke) = (Some((village::THANKS[f as usize].into(), if more { Gives::Trust.text(f) } else { String::new() })), 0.);
                }
            }
            Cmd::Trip(i) => self.advance(|r| {
                r.depart(i);
                // An Elder leaves you no map to study.
                if r.trip.as_ref().is_some_and(|t| matches!(t.stops[0].goal, Goal::Elder | Goal::Hart)) { r.go(0) }
            }),
            Cmd::Turn => {
                self.advance(Run::turn_back);
                self.place = Place::Ways;
            }
            Cmd::Stop(i) => self.advance(|r| r.go(i)),
            Cmd::GoHome => {
                // The bell calls you in, if there is one.
                if self.run().is_some_and(|r| r.home.level(House::Tower) > 0) { self.cues.push(("long-bell", 0.4, 1.)) }
                self.advance(Run::go_home)
            }
            Cmd::Proceed => self.advance(Run::proceed),
            Cmd::Meet(i) => {
                self.sounds.push(if i.is_some() { "yeni" } else { "step" });
                self.advance(|r| r.choose_meet(i))
            }
            Cmd::Fire(i) => {
                self.sounds.push("can");
                self.advance(|r| r.choose_fire(i))
            }
            Cmd::Tale(i) => {
                self.sounds.push("yeni");
                self.advance(|r| r.choose_tale(i))
            }
            Cmd::Relic(i) => {
                self.sounds.push("seviye");
                self.advance(|r| r.choose_relic(i))
            }
            Cmd::Mother(id) => {
                self.cry(id, Mood::Happy);
                self.pair = if self.pair.0 == Some(id) { (None, None) } else { (Some(id), None) }
            }
            Cmd::Father(id) => {
                self.cry(id, Mood::Happy);
                self.pair.1 = if self.pair.1 == Some(id) { None } else { Some(id) }
            }
            Cmd::Mate(fate) => {
                let Some(run) = self.run() else { return };
                let pair = pages::parents(run, self.pair).map(|(a, b)| (a.id, b.id));
                self.sounds.push("born");
                self.advance(|r| r.mate(pair));
                self.fate = fate;
            }
            Cmd::Take(id) => self.advance(|r| {
                r.adopt(id, false);
                for h in r.offers().into_iter().filter(|h| h.id != id && !h.family()) { r.adopt(h.id, true) }
                r.proceed()
            }),
            Cmd::Leave => {
                let fate = self.fate.take();
                self.advance(|r| {
                    let young = r.offers();
                    match fate {
                        Some(Fate::With) => young.last().into_iter().for_each(|h| r.adopt(h.id, false)),
                        Some(Fate::Home) => young.last().into_iter().for_each(|h| r.adopt(h.id, true)),
                        Some(Fate::Pack) => {}
                        // Nobody was asked: whoever still finds a bed goes home.
                        None => young.iter().for_each(|h| if !r.home.full() { r.adopt(h.id, true) }),
                    }
                    r.proceed()
                })
            }
        }
    }
    pub fn update(&mut self, dt: f32) {
        self.now += dt;
        if self.menu.is_none() {
            self.t += dt;
        }
        // Reading a page takes no time, and nobody speaks while the board still moves.
        let word = self.run().and_then(|r| r.lore.word.as_ref()).map(|w| (w.who, w.line));
        if self.said.0 != word || self.t < battle::TITLE && self.fight().is_some_and(|f| f.turn == 1) { self.said = (word, 0.) } else if self.idle() && self.menu.is_none() { self.said.1 += dt }
        self.asked = if self.idle() && self.fight().is_some_and(|f| !f.kneeling.is_empty()) { self.asked + dt } else { 0. };
        self.veil = (self.veil - dt * 2.4).max(0.);
        if let Some(r) = &mut self.refusal {
            r.1 += dt;
            if r.1 > 1.6 {
                self.refusal = None;
            }
        }
        self.spoke += dt;
        if let Some(r) = self.save.run.as_ref().filter(|r| self.page == Page::Run && matches!(r.stage, Stage::Home)) {
            // The rooms and the map hide the village, but it goes on.
            self.town.host = if let Some(Menu::Talk(f)) = self.menu { Some(f) } else { None };
            self.town.update(dt, r);
            self.sounds.append(&mut self.town.sounds);
            // On the first evening Edda does not wait to be asked.
            let chest = r.folk.wish == 1 && self.menu.is_none() && self.place == Place::Village && self.town.t > 7.6 && self.town.t - dt <= 7.6;
            if chest { (self.menu, self.t, self.spoke) = (Some(Menu::Talk(Folk::Edda)), 0., 0.) }
        }
        if self.page != Page::Run || self.menu.is_some() && !matches!(self.menu, Some(Menu::Talk(_))) {
            return;
        }
        if let Some(Stage::Dusk(d)) = self.save.run.as_ref().map(|r| &r.stage) {
            // The first cry is the child's own, and the bell is a small one that agrees with the music box.
            let child = d.born.first().map_or(("yelp", 1.), |h| voice(h, Mood::Happy));
            let due = pages::dusk_cues(d).into_iter().filter(|c| c.0 > self.t - dt && c.0 <= self.t);
            self.cues.extend(due.map(|c| match c.1 {
                "yelp" => (child.0, 0.5, child.1),
                "long-bell" => ("short-bell", 0.4, 1.),
                other => (other, 0.5, 1.),
            }));
        }
        let Some(Stage::Fight(f)) = self.save.run.as_ref().map(|r| &r.stage) else { return };
        let Some(show) = &mut self.show else { return };
        show.update(dt, f);
        self.cues.append(&mut show.sounds);
        if f.over.is_some() && !show.busy() && show.over.is_some_and(|o| o.1 > match o.0 { Outcome::Dead => 4., Outcome::Goal => 2.6, Outcome::Failed => 3. }) {
            self.advance(Run::leave);
        }
    }
    /// The page asks something and you have had time to see what.
    pub fn settled(&self) -> bool {
        const LOOK: f32 = 0.45;
        self.menu.is_some() || self.page != Page::Run || match self.run().map(|r| &r.stage) {
            Some(Stage::Fight(f)) => f.kneeling.is_empty() || self.asked > LOOK,
            Some(Stage::Dusk(_)) => true,
            _ => self.t > LOOK,
        }
    }
    /// What a key does here.
    fn key(&self, keys: &Input) -> Option<Cmd> {
        use KeyCode::*;
        let hit = |k| keys.just_pressed(k);
        let digit = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7].into_iter().position(hit);
        let go = hit(Enter) || hit(NumpadEnter) || hit(Space);
        if hit(F11) {
            return Some(Cmd::Full);
        }
        if let Some(m) = self.menu {
            let run = self.run();
            if let (Menu::Talk(f), Some(r), Some(d)) = (m, run, digit) {
                if f == Folk::Edda && d < r.folk.chest.len() { return Some(Cmd::Chest(d)) }
                if d < 2 && self.reply.is_none() && r.scene(f).is_some() && r.wish().is_none_or(|w| w.0 != f) { return Some(Cmd::Answer(d)) }
            }
            if let (Menu::Talk(f), Some(r)) = (m, run) && (go || digit == Some(0)) && self.reply.is_none() && r.wish() == Some((f, true)) {
                match r.folk.wish { 2 => return Some(Cmd::SendCub), 3 => return Some(Cmd::Build(House::Forge)), 4 => return Some(Cmd::TakeParts), _ => {} }
            }
            let asks = matches!(m, Menu::Bury | Menu::House(_)) || matches!(m, Menu::Talk(f) if self.reply.is_none() && run.is_some_and(|r| crate::town::wants(r, f) || r.scene(f).is_some()));
            return if hit(Escape) || m == Menu::Bag && hit(KeyB) || go && !asks { Some(Cmd::Close) } else { None };
        }
        match (self.page, self.run().map(|r| &r.stage)) {
            (Page::Title, r) => go.then_some(if r.is_some_and(|r| !matches!(r, Stage::End(_))) { Cmd::Resume } else { Cmd::Heroes }),
            _ if go && let Some(n) = notes::now(self).filter(|n| n.read) => Some(Cmd::Learn(n.key)),
            (Page::Story(_) | Page::Farewell(_), _) => if hit(Escape) { Some(Cmd::Skip) } else { go.then_some(Cmd::Next) },
            (Page::Heroes, _) if hit(Escape) => Some(Cmd::Home),
            (Page::Grove, _) => (hit(Escape) || go).then_some(self.way_out),
            (Page::Stones, r) => (hit(Escape) || go).then_some(if matches!(r, Some(Stage::End(_))) { Cmd::Home } else { Cmd::Grove }),
            (Page::Heroes, _) => digit.filter(|&d| d < 3).map(Cmd::Hero).or(go.then_some(Cmd::Begin)),
            (_, Some(Stage::Fight(f))) => {
                if hit(Escape) {
                    return Some(if self.aim.is_some() { Cmd::Aim(self.aim.unwrap()) } else { Cmd::Open(Menu::Pause) });
                }
                if !self.idle() {
                    return None;
                }
                if !f.kneeling.is_empty() {
                    return match digit {
                        Some(0) => Some(Cmd::Finish),
                        Some(1) => Some(Cmd::Spare(battle::weakest(f))),
                        _ => None,
                    };
                }
                // The beasts come right after the skills, however many there are.
                let n = f.skills().len();
                let tool = [KeyZ, KeyX, KeyC].into_iter().position(hit).filter(|&t| t < f.hero.tools.len()).map(|t| Cmd::Aim(TOOL + t));
                digit.map(|d| Cmd::Aim(if d < n { d } else { BEAST + d - n })).or(tool).or((hit(Space) || hit(KeyE)).then_some(Cmd::End))
            }
            (_, Some(Stage::Home)) if hit(Escape) && self.place != Place::Village => Some(Cmd::Place(Place::Village)),
            _ if hit(Escape) => Some(Cmd::Open(Menu::Pause)),
            (_, Some(Stage::Home | Stage::Map(_) | Stage::Spoils(_) | Stage::Tinker(_) | Stage::Meet(_))) if hit(KeyB) => Some(Cmd::Open(Menu::Bag)),
            (_, Some(Stage::Dusk(d))) => go.then(|| pages::onward(self, d)),
            (_, Some(Stage::Relic(r))) => digit.filter(|&d| d < r.len()).map(Cmd::Relic),
            (_, Some(Stage::Boon(b))) => digit.filter(|&d| d < b.len()).map(Cmd::Boon),
            (_, Some(Stage::Home)) => match self.place {
                // The golden button, or else the first wishes, one after the other.
                Place::Village if self.town.climbs() => None,
                Place::Village => go.then(|| match self.run().map(|r| (r.folk.wish, r.folk.dig, r.wish())) {
                    Some((_, true, _)) => Cmd::Sleep,
                    Some((1 | 2, _, Some((f, true)))) => Cmd::Talk(f),
                    _ => Cmd::Place(Place::Ways),
                }),
                Place::Ways => digit.or(go.then_some(0)).filter(|&d| d < self.run().map_or(0, |r| r.home.trips.len())).map(Cmd::Trip),
                _ => None,
            },
            (_, Some(Stage::Map(_))) => {
                let t = self.run()?.trip.as_ref()?;
                let ahead = t.ahead();
                digit.or((go && ahead.len() == 1).then_some(0)).and_then(|d| ahead.get(d)).map(|&i| Cmd::Stop(i)).or((hit(KeyH) && t.at.is_some()).then_some(Cmd::GoHome))
            }
            (_, Some(Stage::Spoils(_) | Stage::Tinker(_))) => go.then_some(Cmd::Proceed),
            (_, Some(Stage::Page(_))) => go.then_some(Cmd::Next),
            (_, Some(Stage::Meet(m))) => digit.filter(|&d| m.ways.get(d).is_some_and(|w| self.run().is_some_and(|r| r.can_pay(&w.0)))).map(|d| Cmd::Meet(Some(d))),
            (_, Some(Stage::Fire)) => digit.filter(|&d| d < 3 && (d != 1 || self.run().is_some_and(|r| r.beast.is_some()))).map(Cmd::Fire),
            (_, Some(Stage::Tale(t))) => digit.filter(|&d| self.run().is_some_and(|r| t.open(r, d))).map(Cmd::Tale),
            (_, Some(Stage::End(_))) => go.then_some(Cmd::Stones),
            _ => None,
        }
    }
}

/// One frame: what you did, what it leads to, and the page as it looks now.
pub fn frame(g: &mut Game, art: &mut Art, hands: &Input) -> Sheet {
    let dt = hands.dt.min(0.08);
    let look = hands.look;
    let there = g.hot == Some(Cmd::End);
    g.left = if g.show.as_ref().is_some_and(|s| s.busy()) { true } else { g.left && there };
    g.peek = if !g.idle() { 0. } else if look { g.peek.max(REST_ON) + dt } else if there && !g.left { g.peek + dt } else { 0. };
    // Holding the button hurries the pack along.
    let haste = hands.left && g.show.as_ref().is_some_and(|s| s.busy());
    g.update(if haste { dt * 2.5 } else { dt });
    let size = Vec2::from(hands.size).max(Vec2::ONE);
    let scale = (size.x / 1600.).min(size.y / 900.).max(0.01);
    let at = (Vec2::from(hands.mouse) - size * 0.5) / scale + vec2(800., 450.);

    // The cursor is on something you could do: work out where it leads, once.
    let act = match g.hot.filter(|_| g.idle()) {
        Some(Cmd::Walk(h)) => Some(Act::Walk(h)),
        Some(Cmd::Use(i, h)) => g.fight().map(|f| deed(f, i, h)),
        // A quake needs no target, so its button shows what it would do.
        Some(Cmd::Aim(i)) if i >= TOOL => g.fight().filter(|f| f.hero.tools.get(i - TOOL).is_some_and(|t| !t.thrown())).map(|f| Act::Tool(i - TOOL, f.at)),
        Some(Cmd::Aim(i)) => g.fight().filter(|f| f.ready(i) && f.skills()[i].skill == Skill::Quake).and_then(|f| Some(Act::Use(i, *f.targets(i).first()?))),
        _ => None,
    };
    if g.plan.as_ref().map(|p| p.act) != act {
        g.plan = act.and_then(|act| {
            let f = g.fight()?;
            let after = f.after(act)?;
            let mut omen = Omen::read(&after);
            omen.loss += f.hero.hp - after.hero.hp;
            omen.dead |= after.over == Some(Outcome::Dead);
            Some(Plan { act, omen, after })
        });
    }

    let aiming = matches!(act, Some(Act::Use(..))) || matches!(act, Some(Act::Tool(..))) && g.aim.is_some();
    if let Some(s) = &mut g.show {
        s.point(at, aiming);
    }
    if std::mem::take(&mut g.fresh)
        && let Some(run) = g.run()
    {
        // Fetch every figure of the scene before it steps up, and what a hare would make of it.
        let older: Vec<Hunter> = run.fight().iter().flat_map(|f| f.units.iter().map(|u| Hunter { fed: (u.hunter.fed + 1).min(2), ..u.hunter.clone() })).collect();
        let cast: Vec<&Hunter> = match &run.stage {
            Stage::Fight(f) => f.units.iter().map(|u| &u.hunter).chain(&f.cub).chain(&older).collect(),
            Stage::Dusk(d) => d.grown.iter().chain(&d.mine).flat_map(|g| [&g.0, &g.1]).chain(&d.freed).chain(&d.stranger).chain(&d.born).chain(&d.finished).chain(&d.pack).collect(),
            Stage::Meet(m) => vec![&m.who],
            _ => run.pack.iter().chain(run.beast.iter().map(|b| &b.0)).chain(run.home.den.iter().map(|k| &k.h)).chain(run.home.tidings.iter().filter_map(|t| t.who.as_ref())).collect(),
        };
        let mut worn: Vec<String> = cast.into_iter().map(|h| wear(h, art).0).collect();
        worn.push(hero_sheet(run.hero.class));
        art.keep(&worn);
        for w in &worn {
            art.get(w);
        }
        // The rooms of the village stand ready before you walk in.
        if matches!(run.stage, Stage::Home) || run.home.visits == 0 {
            for n in village::FACES { art.get(&format!("folk/{n}-figure")); art.get(&format!("folk/{n}-large")); art.get(&format!("folk/{n}")); }
            for n in ["anvil", "straw", "cart", "soup", "scaffold", "boards", "den-0", "den-1", "market-0", "market-1", "forge-0", "forge-1", "tower-0", "tower-1"] { art.get(&format!("village/{n}")); }
            art.get("fields/village");
        }
        if matches!(run.stage, Stage::Home) {
            ["in-den", "in-market", "in-forge", "map", "life"].iter().for_each(|n| { art.get(&format!("fields/{n}")); });
        }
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
    match g.page {
        Page::Title => pages::title(&mut page, g),
        Page::Story(i) => village::story(&mut page, g, i),
        Page::Farewell(i) => village::farewell(&mut page, g, i),
        Page::Heroes => pages::heroes(&mut page, g),
        Page::Grove => pages::grove(&mut page, g),
        Page::Stones => life::stones(&mut page, g),
        Page::Run => match g.run().map(|r| &r.stage) {
            Some(Stage::Fight(f)) => battle::draw(&mut page, g, f),
            Some(Stage::Dusk(d)) => pages::dusk(&mut page, g, d),
            Some(Stage::Boon(b)) => pages::boon(&mut page, g, b),
            Some(Stage::Relic(r)) => pages::relic(&mut page, g, r),
            Some(Stage::Home) => match g.place {
                Place::Village => village::village(&mut page, g),
                Place::Den => village::den(&mut page, g),
                Place::Market => village::market(&mut page, g),
                Place::Forge => village::forge(&mut page, g),
                Place::Ways => village::ways(&mut page, g),
            },
            Some(Stage::Map(r)) => village::map(&mut page, g, r),
            Some(Stage::Spoils(s)) => village::spoils(&mut page, g, s),
            Some(Stage::Meet(m)) => village::meet(&mut page, g, m),
            Some(Stage::Tinker(_)) => village::tinker(&mut page, g),
            Some(Stage::Fire) => village::fire(&mut page, g),
            Some(Stage::Page(i)) => village::page(&mut page, g, *i),
            Some(Stage::Tale(t)) => pages::tale(&mut page, g, *t),
            Some(Stage::End(won)) => pages::end(&mut page, g, *won),
            None => pages::title(&mut page, g),
        },
    }
    let note = notes::now(g);
    if g.noted.0 != note.as_ref().map(|n| n.key) { g.noted = (note.as_ref().map(|n| n.key), g.now) }
    if let Some(n) = &note { notes::draw(&mut page, g, n) }
    match g.menu {
        Some(Menu::Talk(f)) => {
            page.cover(0.3);
            village::talk(&mut page, g, f);
        }
        Some(m) => pages::menu(&mut page, g, m),
        None => {}
    }
    // After a click the board has changed under a mouse that hasn't moved. That is no wish yet.
    if g.pressed.is_some_and(|p| p.distance(at) > 12.) || g.fight().is_none() {
        g.pressed = None;
    }
    let still = g.pressed.is_some();
    let alt = page.alt;
    let hot = page.hot.filter(|c| hands.focused && !(still && matches!(c, Cmd::Walk(_) | Cmd::No(_))));
    if let Some((why, t)) = g.refusal {
        // Said in the place of the tooltip, so neither hides the other.
        page.tip = None;
        page.loud(800., 728. - 14. * ease(t * 4.), 24., MILK, 1. - span(t, 1.1, 0.5), why);
    }
    page.tooltip();
    if g.unsaved {
        page.rect(800., 884., 620., 30., INK, 0.9);
        page.cap(800., 884., 18., CORAL, "Your progress can't be saved. Is the disk full?");
    }
    let veil = ease(g.veil);
    page.rect(800., 450., 5000., 3000., INK, veil);
    let sheet = page.sheet;
    g.hot = hot;

    let mut click = hands.left_hit.then_some(hot).flatten();
    // What you ask for while your last move still plays is done as soon as it has.
    if g.show.as_ref().is_some_and(|s| s.mine()) {
        let end = hands.just_pressed(KeyCode::KeyE) || hands.just_pressed(KeyCode::Space);
        if end || hands.left_hit {
            g.early = Some((at, end, 0.));
        }
    }
    if let Some((p, end, t)) = g.early {
        g.early = (t < 0.4).then_some((p, end, t + dt));
        if g.idle() && g.fight().is_some_and(|f| f.kneeling.is_empty()) && (end || p.distance(at) < 12. && hot.is_some()) {
            click = click.or(if end { Some(Cmd::End) } else { hot.filter(|c| matches!(c, Cmd::Walk(_) | Cmd::Use(..) | Cmd::Aim(_))) });
            g.early = None;
        }
    }
    let back = hands.right_hit.then_some(if matches!(g.menu, Some(Menu::Life(_))) { Some(Cmd::Close) } else { g.aim.map(Cmd::Aim).or(alt) }).flatten();
    if matches!(click, Some(Cmd::Walk(_) | Cmd::Use(..))) {
        g.pressed = Some(at);
    }
    // The way down is open: a click takes it.
    if hands.left_hit && let Some(o) = g.show.as_mut().and_then(|s| s.over.as_mut()).filter(|o| o.1 > 0.7) {
        o.1 = 99.;
    }
    // A click on nothing hurries you up the stairs.
    let hurry = click.is_none() && hands.left_hit || hands.just_pressed(KeyCode::Enter) || hands.just_pressed(KeyCode::Space);
    let key = g.key(hands);
    if hurry && g.menu.is_none() && g.page == Page::Run && g.town.climbs() {
        if let Some(r) = &g.save.run { g.town.skip(r) }
    }
    if let Some(c) = click.or(back).or(key).filter(|_| hands.focused && g.veil < 0.6 && g.settled()) {
        g.command(c);
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_descent_survives_the_disk_and_a_broken_file_is_kept() {
        let dir = std::env::temp_dir().join(format!("nights-{}", std::process::id()));
        let path = dir.join("nights-13.json");
        let mut g = Game::open(path.clone());
        g.save.run = Some(Run::new(Class::Saye, 5));
        g.act(Act::End);
        let back = Game::open(path.clone());
        assert_eq!(serde_json::to_string(&back.save).unwrap(), serde_json::to_string(&g.save).unwrap());
        assert_eq!(back.fight().unwrap().turn, 2);
        // People remember a winter you walk out of.
        let mut left = Game::open(path.clone());
        left.part();
        assert!(left.run().is_none() && left.save.past.last.as_ref().is_some_and(|l| l.hero == Class::Saye && !l.won));
        std::fs::write(&path, b"{\"version\":13,\"run\":{").unwrap();
        assert!(Game::open(path.clone()).run().is_none());
        assert!(path.with_extension("unread-1.json").exists() && path.exists(), "what is left is written at once");
        // Only the descent is broken: what you have won stays, and nothing kept aside is written over.
        std::fs::write(&path, br#"{"version":13,"wins":3,"run":{"night":2}}"#).unwrap();
        let g = Game::open(path.clone());
        assert!((g.run().is_none(), g.save.wins) == (true, 3) && path.with_extension("unread-2.json").exists());
        assert_eq!(Game::open(path.clone()).save.wins, 3);
        std::fs::remove_file(&path).unwrap();
        // Dawns, settings and the Grove of older versions carry over, their files stay as they were.
        let old = br#"{"version":9,"sound":false,"wins":2,"best":9,"hero":2,"taught":true,"run":null}"#;
        std::fs::write(dir.join("nights-9.json"), old).unwrap();
        let g = Game::open(path.clone());
        assert_eq!((g.save.sound, g.save.wins, g.save.coldest, g.save.hero, g.save.learnt, g.save.best), (false, 2, 1, 2, 0, 0));
        assert_eq!(std::fs::read(dir.join("nights-9.json")).unwrap(), old);
        let new = br#"{"version":10,"wins":1,"hero":1,"grove":[["Fox",null]],"run":{"night":4}}"#;
        std::fs::write(dir.join("nights-10.json"), new).unwrap();
        let g = Game::open(path);
        assert_eq!((g.save.wins, g.save.hero, g.save.grove.len(), g.run().is_none()), (1, 1, 1, true));
        assert_eq!(std::fs::read(dir.join("nights-10.json")).unwrap(), new);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_winter_leaves_its_best_lives_in_stone() {
        let dir = std::env::temp_dir().join(format!("stones-{}", std::process::id()));
        let path = dir.join("nights-13.json");
        let mut g = Game::open(path.clone());
        let mut run = Run::new(Class::Boran, 9);
        for h in run.pack.clone().iter().take(5) { run.lore.lives.entry(h.id).or_default().deeds = vec![(1, Deed::Met(0)), (2, Deed::Spared), (4, Deed::Spared)] }
        g.save.run = Some(run);
        g.advance(|r| r.stage = Stage::End(false));
        assert_eq!(g.save.stones.len(), 3);
        assert_eq!(Game::open(path).save.stones, g.save.stones);
        std::fs::remove_dir_all(dir).unwrap();
    }
    /// The number on the End Turn button is a promise.
    #[test]
    fn the_omen_comes_true() {
        for seed in 0..40 {
            let mut run = Run::new(Class::Lal, seed);
            for _ in 0..8 {
                let f = run.fight().unwrap();
                if f.over.is_some() {
                    break;
                }
                let (o, hp) = (Omen::read(f), f.hero.hp);
                run.act(Act::End).unwrap();
                let f = run.fight().unwrap();
                assert_eq!((hp - f.hero.hp, f.over == Some(Outcome::Dead)), (o.loss, o.dead));
                // The pack may have beaten somebody for you.
                while run.fight().is_some_and(|f| f.over.is_none() && !f.kneeling.is_empty()) {
                    run.act(Act::Finish).unwrap();
                }
            }
        }
    }
}
