//! The page you are on, the descent you are in, and what your clicks mean.
use crate::{battle, kit::*, night, notes, pages, paint::*, show::{Show, hero_sheet, wear}, sound::{Mood, voice}, village::{self, Place}};
use nights_rules::{Event, *};
use serde::{Deserialize, Serialize};
use std::{collections::{HashMap, HashSet}, io::ErrorKind, path::{Path, PathBuf}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    Resume,
    Heroes,
    Hero(usize),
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
    /// Leaves the hunt. Whoever still stands stays alive.
    Leave,
    Next,
    /// A card for the new level.
    Card(usize),
    /// The learned skill that makes room for the card you chose.
    Swap(usize, usize),
    Relic(usize),
    /// The story has been told often enough.
    Skip,
    Place(Place),
    /// The beast you look at in the den.
    Pick(u32),
    /// It walks with you from now on.
    Take(u32),
    Pet(u32),
    Buy(usize),
    SellPart(Gift),
    SellItem(Item),
    Dress(Item),
    Forge(Item),
    /// One of tonight's hunts.
    Road(usize),
    /// The Hart kneels: let it live or not.
    Judge(bool),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Menu {
    Pause,
    Help,
    /// Starting over buries the winter you are in.
    Bury,
    /// Which learned skill goes for this card.
    Swap(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    /// How it all begins, picture by picture.
    Story(usize),
    /// Everybody has come to the stairs to see you off.
    Farewell(usize),
    Heroes,
    Run,
}

const VERSION: u32 = 14;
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
    /// Lines of Mina's notebook you know, a bit for each `notes::Key`.
    pub learnt: u64,
    /// You know how it all began and who saw you off. The other number: pages of the diary.
    pub begun: bool,
    pub pages: usize,
    pub run: Option<Run>,
}
impl Default for Save {
    fn default() -> Self {
        Self { version: VERSION, sound: true, music: true, full: false, still: false, wins: 0, best: 0, hero: 0, learnt: 0, begun: false, pages: 0, run: None }
    }
}
/// Next to the saves of older versions, under its own name.
fn location() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"))
        .join("dipkok/nights-14.json")
}
/// A stored winter you can go on with: nothing of it is out of the world, and the page it stands on has a way on.
fn sound(r: &Run) -> bool {
    r.sound() && match &r.stage {
        Stage::Fight(_) => r.road.is_some(),
        Stage::Cards(c) => !c.is_empty(),
        Stage::Relic(all) => !all.is_empty(),
        Stage::Page(i) => *i < PAGES.len(),
        _ => true,
    }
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
            s.run = serde_json::from_value(run).ok().filter(sound);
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
    /// What older versions left: settings and dawns. Their winters follow other rules and stay in their own file.
    fn older(path: &Path) -> Self {
        let mut s = Self::default();
        let Some(v) = ["nights-13.json", "nights-12.json", "nights-11.json", "nights-10.json", "nights-9.json"].iter().find_map(|n| serde_json::from_slice::<serde_json::Value>(&std::fs::read(path.with_file_name(n)).ok()?).ok()) else { return s };
        let flag = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        (s.sound, s.music, s.full, s.still) = (flag("sound", true), flag("music", true), flag("full", false), flag("still", false));
        s.wins = v["wins"].as_u64().unwrap_or(0) as u32;
        s.hero = v["hero"].as_u64().unwrap_or(0).min(2) as usize;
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
    pub dead: bool,
    pub drain: i32,
    /// The goal will be reached before the night is over.
    pub done: bool,
    /// What each hunter will take from you.
    pub blows: HashMap<u32, i32>,
    /// Who will die tonight, and how.
    pub dies: Vec<(u32, Way)>,
    /// What each hunter will lose to its friends.
    pub hurt: HashMap<u32, i32>,
    /// Whose blows will land on somebody, or on a stone.
    pub hits: HashSet<u32>,
    /// Stones that will break.
    pub breaks: Vec<Hex>,
    /// Where you will stand afterwards.
    pub at: Option<Hex>,
    /// The board as it will be at your next turn.
    pub after: Option<Box<Fight>>,
}
impl Omen {
    pub fn read(f: &Fight) -> Self {
        let c = f.forecast();
        let mut o = Self { loss: c.loss, dead: c.after.over == Some(Outcome::Dead), done: f.quest == Quest::Open && c.after.quest == Quest::Won, ..default() };
        o.at = Some(c.after.at).filter(|&h| h != f.at);
        let mut by: Option<u32> = None;
        for e in c.events {
            let struck = match e {
                Event::Hurt(Who::Unit(id), ..) | Event::Shove(Who::Unit(id), ..) | Event::Daze(id) => by.filter(|&b| b != id),
                Event::Hurt(..) | Event::Shove(..) | Event::Drain(_) | Event::Break(_) => by,
                _ => None,
            };
            o.hits.extend(struck);
            match e {
                Event::Strike(Who::Unit(id), ..) | Event::Cast(Who::Unit(id), ..) | Event::Great(id, _) => by = Some(id),
                Event::Poison(_) | Event::Dark(_) | Event::Burst(_) | Event::Pop(_) | Event::Gust(_) | Event::Herd(..) | Event::Turf(..) | Event::Roar(_) => by = None,
                Event::Drain(n) => o.drain += n,
                Event::Break(h) => o.breaks.push(h),
                Event::Die(id, way, _) => o.dies.push((id, way)),
                Event::Hurt(Who::Unit(id), n) => *o.hurt.entry(id).or_default() += n,
                Event::Hurt(Who::Hero, n) => if let Some(id) = by { *o.blows.entry(id).or_default() += n },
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
pub fn deed(f: &Fight, i: usize, h: Hex) -> Act {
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
    /// What Mina would do here, as long as there is something to learn.
    pub mina: notes::Plan,
    /// Ending the turn would kill you, and you have been told: when. The next press does it.
    pub warned: Option<f32>,
    /// The line of her notebook that is up, and since when.
    pub noted: (Option<u8>, f32),
    /// The hunt and the turn in which she last told you something.
    pub told: Option<(i32, i32)>,
    /// What the action under the cursor would lead to.
    pub plan: Option<Plan>,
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
    /// A new scene is up: paintings of the last pack can go.
    fresh: bool,
    /// Where you are in the village, and the beast you are thinking about there.
    pub place: Place,
    pub pick: Option<u32>,
    /// Where the story leads to when it has been told.
    way_out: Cmd,
    /// Whom you petted last, and when.
    pub petted: Option<(u32, f32)>,
    /// Everybody who walks about in it.
    pub town: crate::town::Town,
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
            early: None, place: Place::Village, pick: None, town: default(), way_out: Cmd::Heroes, petted: None, peek: 0., left: false, pressed: None, unsaved: false, quit: false, lean: Vec2::ZERO, save, page: Page::Title, menu: None, show: None, aim: None, omen: default(), mina: default(), warned: None, noted: (None, 0.), told: None, plan: None, t: 0., now: 0., veil: 1., refusal: None,
            sounds: vec![], cues: vec![], hot: None, fresh: true, path,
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
        self.show = self.fight().map(Show::new);
        self.fresh = true;
        if let Some(r) = self.save.run.as_ref().filter(|r| self.page == Page::Run && matches!(r.stage, Stage::Home)) { self.town.enter(r) }
        self.foresee();
    }
    fn foresee(&mut self) {
        self.omen = self.fight().map(Omen::read).unwrap_or_default();
        (self.plan, self.warned) = (None, None);
        let new = [notes::Key::Step, notes::Key::End, notes::Key::Hit, notes::Key::Kill, notes::Key::Crown, notes::Key::Cub].iter().any(|k| k.new(self));
        self.mina = self.fight().filter(|_| new).map(notes::Plan::new).unwrap_or_default();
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
                self.save.learnt |= known;
                self.aim = None;
                self.foresee();
                self.store();
            }
            Err(why) => self.refuse(why),
        }
    }
    fn learn(&mut self, k: u8) {
        self.save.learnt |= 1 << k;
        self.told = self.run().map(|r| (r.hunt, r.fight().map_or(0, |f| f.turn)));
    }
    /// Whoever goes on has read what was up, if there was time to.
    fn heed(&mut self) {
        let up = notes::now(self).filter(|n| n.read && self.noted.0 == Some(n.key) && self.now - self.noted.1 > notes::READ);
        if let Some(n) = up { self.learn(n.key) }
    }
    /// Ending the turn now would kill you, and you may not have seen it.
    fn asks(&self) -> bool {
        self.omen.dead && self.warned.is_none_or(|t| self.now - t < 0.35)
    }
    fn refuse(&mut self, why: impl Into<String>) {
        self.refusal = Some((why.into(), 0.));
        self.sounds.push("no");
    }
    /// One of your own at home, or one of the family scene, answers you.
    fn cry(&mut self, id: u32, m: Mood) {
        let Some(run) = &self.save.run else { return };
        let h = run.camp.den.iter().chain(run.beasts.iter().map(|b| &b.0)).find(|h| h.id == id);
        let said = h.map(|h| voice(h, m));
        self.cues.extend(said.map(|(name, speed)| (name, 0.45, speed)));
    }
    fn advance(&mut self, step: impl FnOnce(&mut Run)) {
        if let Some(run) = &mut self.save.run {
            step(run);
            self.save.best = self.save.best.max(run.night());
            if matches!(run.stage, Stage::End(true)) { self.save.wins += 1 }
            self.save.pages = self.save.pages.max(run.pages);
        }
        self.scene();
        self.store();
    }
    /// Something small on the page you are on: it changes, but the page stays.
    fn tend(&mut self, sound: &'static str, step: impl FnOnce(&mut Run)) {
        if let Some(run) = &mut self.save.run {
            step(run);
        }
        self.sounds.push(sound);
        self.store();
    }
    pub fn command(&mut self, c: Cmd) {
        self.sounds.extend(match c {
            Cmd::Walk(_) | Cmd::Use(..) | Cmd::No(_) => None,
            Cmd::End if self.asks() => None,
            Cmd::Place(Place::Village) => Some("shut"),
            Cmd::Place(Place::Den | Place::Market | Place::Forge) => Some("door"),
            Cmd::Place(_) | Cmd::Open(Menu::Help) | Cmd::Learn(_) | Cmd::Again => Some("paper"),
            Cmd::Next if matches!(self.page, Page::Story(_) | Page::Farewell(_)) => Some("paper"),
            Cmd::Road(_) | Cmd::Leave => Some("leave"),
            _ => Some("sec"),
        });
        if matches!(c, Cmd::Walk(_) | Cmd::Use(..) | Cmd::End | Cmd::Leave | Cmd::Next | Cmd::Place(_) | Cmd::Road(_)) { self.heed() }
        match c {
            Cmd::Heroes if self.menu.is_none() && self.alive() => self.menu = Some(Menu::Bury),
            Cmd::Resume | Cmd::Heroes if !self.save.begun && self.page != Page::Heroes => {
                self.way_out = c;
                self.go(Page::Story(0))
            }
            Cmd::Resume => self.go(Page::Run),
            Cmd::Heroes => self.go(Page::Heroes),
            // The story leads to where you were going when it began.
            Cmd::Skip if matches!(self.page, Page::Story(_)) => match self.way_out {
                Cmd::Heroes => self.go(Page::Heroes),
                Cmd::Resume => self.set_off(),
                _ => self.go(Page::Title),
            },
            Cmd::Skip => self.set_off(),
            Cmd::Learn(k) => {
                self.learn(k);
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
            Cmd::Begin => {
                let class = CLASSES[self.save.hero.min(2)];
                // NIGHTS_SEED: the same winter again, for comparing pictures.
                let seed = std::env::var("NIGHTS_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64));
                let mut run = Run::new(class, seed);
                run.pages = self.save.pages.min(PAGES.len() - 1);
                self.save.run = Some(run);
                self.store();
                self.go(if self.save.begun { Page::Run } else { Page::Farewell(0) });
            }
            Cmd::Home => {
                if self.run().is_some_and(|r| matches!(r.stage, Stage::End(_))) { self.save.run = None }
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
                let toggle = if self.aim == Some(i) { None } else { Some(i) };
                if i >= TOOL {
                    let spots = spots(f, i);
                    return match f.hero.tools.get(i - TOOL) {
                        None => {}
                        Some(Tool::Snare) if spots.is_empty() => self.refuse(format!("A snare holds only somebody with {SNARE} HP or less.")),
                        Some(Tool::Cake) if spots.is_empty() => self.refuse("You are not hurt."),
                        _ if spots.is_empty() => self.refuse("Nobody in reach."),
                        Some(t) if !t.thrown() => self.act(Act::Tool(i - TOOL, spots[0])),
                        _ => self.aim = toggle,
                    };
                }
                if let Some(u) = beast(f, i) {
                    return match () {
                        _ if u.dazed => self.refuse("It is stunned."),
                        _ if u.sent => self.refuse("It has had its go."),
                        _ if f.ap < f.call() => self.refuse("Not enough flames."),
                        _ => self.aim = toggle,
                    };
                }
                let Some(s) = f.skills().get(i).map(|k| k.skill) else { return };
                if !f.ready(i) {
                    return self.refuse(if f.rest[i] > 0 { "Not recovered yet." } else { "Not enough flames." });
                }
                let spots = f.targets(i);
                match s {
                    _ if spots.is_empty() => {
                        // Somebody is near enough, but something else is wrong.
                        let k = f.skills()[i];
                        let near = f.units.iter().filter(|u| u.up() && (u.foe() || s == Skill::Heave) && u.at.dist(f.at) <= k.range()).min_by_key(|u| (u.hunter.has(Gift::Shell), u.at.dist(f.at) == 1 && s != Skill::Heave));
                        let why = near.map_or(if k.range() == 1 { "Nobody is beside you." } else { "Nobody in reach." }, |u| battle::why(f, i, u));
                        self.refuse(why)
                    }
                    Skill::Quake => self.act(Act::Use(i, spots[0])),
                    _ => self.aim = toggle,
                }
            }
            Cmd::Use(i, h) => {
                let Some(a) = self.fight().map(|f| deed(f, i, h)) else { return };
                self.act(a)
            }
            Cmd::No(why) => self.refuse(why),
            Cmd::End if self.asks() => {
                // Two quick taps are one stray hand.
                self.warned = self.warned.or(Some(self.now));
                self.refuse("That would be your end. Press again if you mean it.")
            }
            Cmd::End => self.act(Act::End),
            Cmd::Leave => self.act(Act::Leave),
            Cmd::Next if let Page::Story(i) = self.page => {
                if i + 1 < STORY.len() { self.go(Page::Story(i + 1)) } else { self.command(Cmd::Skip) }
                if self.page == Page::Story(1) { self.cues.push(("long-bell", 0.5, 1.)) }
            }
            Cmd::Next if let Page::Farewell(i) = self.page => {
                if i < FAREWELL.len() { (self.page, self.t) = (Page::Farewell(i + 1), 0.) } else { self.command(Cmd::Skip) }
            }
            Cmd::Next => match self.run().map(|r| &r.stage) {
                Some(Stage::Page(_)) => self.advance(Run::proceed),
                // A click goes to the next moment of the night, and home after the last.
                Some(Stage::Dusk(d)) => match night::next(d, self.t) {
                    Some(t) => self.t = t,
                    None => self.advance(Run::proceed),
                },
                _ => {}
            },
            Cmd::Card(i) => {
                let full = self.run().is_some_and(|r| matches!(&r.stage, Stage::Cards(c) if matches!(c.get(i), Some(Card::Skill(_)))) && r.hero.learned.len() >= KNOWS);
                if full { return self.menu = Some(Menu::Swap(i)) }
                self.sounds.push("seviye");
                self.advance(|r| r.choose_card(i, 0))
            }
            Cmd::Swap(i, slot) => {
                self.menu = None;
                self.sounds.push("seviye");
                self.advance(|r| r.choose_card(i, slot))
            }
            Cmd::Relic(i) => {
                self.sounds.push("chest");
                self.advance(|r| r.choose_relic(i))
            }
            Cmd::Place(at) => {
                (self.place, self.t, self.pick, self.menu) = (at, 0., None, None);
                self.veil = 0.5;
                // Somebody is always glad that you came.
                let near = self.run().map_or(vec![], |r| r.camp.den.iter().map(|h| h.id).chain(r.beasts.iter().map(|b| b.0.id)).collect::<Vec<_>>());
                if at == Place::Den && !near.is_empty() { self.cry(near[self.now as usize % near.len()], Mood::Happy) }
            }
            Cmd::Pick(id) => {
                self.cry(id, Mood::Happy);
                self.pick = Some(id)
            }
            Cmd::Take(id) => {
                self.cry(id, Mood::Happy);
                self.tend("wear", |r| { r.take_along(id); })
            }
            Cmd::Pet(id) => {
                self.sounds.push("fur");
                self.petted = Some((id, self.now));
                self.cry(id, Mood::Happy)
            }
            Cmd::Buy(i) => {
                if self.run().is_some_and(|r| r.buys(i)) { self.tend("coin", |r| { r.buy(i); }) } else {
                    let full = self.run().is_some_and(|r| matches!(r.camp.shelf.get(i), Some(Some(Good::Tool(_)))) && r.hero.tools.len() >= POCKETS);
                    self.refuse(if full { "Your pockets are full." } else { "Not enough amber." })
                }
            }
            Cmd::SellPart(g) => self.tend("coin", |r| { r.sell_part(g); }),
            Cmd::SellItem(i) => self.tend("coin", |r| { r.sell_item(i); }),
            Cmd::Dress(i) => self.tend("wear", |r| { r.dress(i); }),
            Cmd::Forge(i) => {
                // Whatever Orrin called out about it is done now.
                self.tend("anvil", |r| { if r.forge(i) { r.folk.calls.retain(|c| c.0 != Folk::Orrin) } });
                self.t = 0.;
            }
            Cmd::Road(i) => self.advance(|r| r.go(i)),
            Cmd::Judge(mercy) => {
                self.cues.push(("long-bell", 0.6, if mercy { 1. } else { 0.7 }));
                self.advance(|r| r.judge(mercy))
            }
        }
    }
    pub fn update(&mut self, dt: f32) {
        self.now += dt;
        if self.menu.is_none() {
            self.t += dt;
        }
        self.veil = (self.veil - dt * 2.4).max(0.);
        if let Some(r) = &mut self.refusal {
            r.1 += dt;
            if r.1 > 1.6 + r.0.len() as f32 * 0.02 {
                self.refusal = None;
            }
        }
        if let Some(r) = self.save.run.as_ref().filter(|r| self.page == Page::Run && matches!(r.stage, Stage::Home)) {
            // The rooms and the roads hide the village, but it goes on.
            self.town.update(dt, r);
            self.sounds.append(&mut self.town.sounds);
        }
        if self.page != Page::Run || self.menu.is_some() {
            return;
        }
        // The night goes on by itself, and so does what she says about it.
        if self.noted.0 == Some(notes::Key::Night as u8) && self.now - self.noted.1 > 6. { self.learn(notes::Key::Night as u8) }
        if let Some(Stage::Dusk(d)) = self.save.run.as_ref().map(|r| &r.stage) {
            self.cues.extend(night::cues(d).into_iter().filter(|c| c.0 > self.t - dt && c.0 <= self.t).map(|c| c.1));
        }
        let Some(Stage::Fight(f)) = self.save.run.as_ref().map(|r| &r.stage) else { return };
        let Some(show) = &mut self.show else { return };
        show.calm = self.save.still;
        show.update(dt, f);
        self.cues.append(&mut show.sounds);
        if f.over.is_some() && !show.busy() && show.over.is_some_and(|o| o.1 > match o.0 { Outcome::Dead => 4., Outcome::Goal => 2.6 }) {
            self.advance(Run::leave);
        }
    }
    /// The page asks something and you have had time to see what.
    pub fn settled(&self) -> bool {
        const LOOK: f32 = 0.45;
        // Whoever clicks through the story doesn't choose a hero with the last click.
        self.menu.is_some() || self.page == Page::Heroes && self.t > LOOK || !matches!(self.page, Page::Heroes | Page::Run) || self.page == Page::Run && match self.run().map(|r| &r.stage) {
            Some(Stage::Fight(_) | Stage::Dusk(_)) => true,
            _ => self.t > LOOK,
        }
    }
    /// One step back: what a right click does, and Escape before it opens the menu.
    fn back(&self) -> Option<Cmd> {
        if self.menu.is_some() { return Some(Cmd::Close) }
        match (self.page, self.run().map(|r| &r.stage)) {
            (Page::Heroes, _) => Some(Cmd::Home),
            (Page::Run, Some(Stage::Fight(_))) => self.aim.map(Cmd::Aim),
            (Page::Run, Some(Stage::Home)) if self.place != Place::Village => Some(Cmd::Place(Place::Village)),
            _ => None,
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
        if hit(Escape) && let Some(c) = self.back() { return Some(c) }
        if let Some(m) = self.menu {
            return match m {
                Menu::Swap(i) => digit.filter(|&d| self.run().is_some_and(|r| d < r.hero.learned.len())).map(|d| Cmd::Swap(i, d)),
                Menu::Bury => None,
                _ => go.then_some(Cmd::Close),
            };
        }
        match (self.page, self.run().map(|r| &r.stage)) {
            (Page::Title, r) => go.then_some(if r.is_some_and(|r| !matches!(r, Stage::End(_))) { Cmd::Resume } else { Cmd::Heroes }),
            (Page::Story(_) | Page::Farewell(_), _) => if hit(Escape) { Some(Cmd::Skip) } else { go.then_some(Cmd::Next) },
            (Page::Heroes, _) => digit.filter(|&d| d < 3).map(Cmd::Hero).or(go.then_some(Cmd::Begin)),
            (_, Some(Stage::Fight(f))) => {
                if hit(Escape) {
                    return Some(Cmd::Open(Menu::Pause));
                }
                if !self.idle() {
                    return None;
                }
                // Space also brings you here, so it ends no turn while the name of the hunt is up.
                let end = (hit(Space) || hit(KeyE)) && self.t > battle::TITLE;
                // The beasts come right after the skills, however many there are.
                let n = f.skills().len();
                let tool = [KeyZ, KeyX, KeyC].into_iter().position(hit).filter(|&t| t < f.hero.tools.len()).map(|t| Cmd::Aim(TOOL + t));
                digit.map(|d| Cmd::Aim(if d < n { d } else { BEAST + d - n })).or(tool).or(end.then_some(Cmd::End)).or((hit(KeyH) && f.quest == Quest::Won).then_some(Cmd::Leave))
            }
            _ if hit(Escape) => Some(Cmd::Open(Menu::Pause)),
            (_, Some(Stage::Dusk(_) | Stage::Page(_))) => go.then_some(Cmd::Next),
            (_, Some(Stage::Relic(r))) => digit.filter(|&d| d < r.len()).map(Cmd::Relic),
            (_, Some(Stage::Cards(c))) => digit.filter(|&d| d < c.len()).map(Cmd::Card),
            (_, Some(Stage::Home)) => match self.place {
                Place::Roads => digit.or((go && self.run().is_some_and(|r| r.roads.len() == 1)).then_some(0)).filter(|&d| d < self.run().map_or(0, |r| r.roads.len())).map(Cmd::Road),
                _ => go.then_some(Cmd::Place(Place::Roads)),
            },
            (_, Some(Stage::Mercy)) => digit.filter(|&d| d < 2).map(|d| Cmd::Judge(d == 0)),
            (_, Some(Stage::End(_))) => go.then_some(Cmd::Home),
            _ => None,
        }
    }
}

/// The figures of a stage, by their sheets.
fn cast(run: &Run, art: &Art) -> Vec<String> {
    let all: Vec<&Hunter> = match &run.stage {
        Stage::Fight(f) => f.units.iter().map(|u| &u.hunter).chain(&f.coming).chain(&f.cub).collect(),
        Stage::Dusk(d) => d.dead.iter().map(|x| &x.0).chain(d.grown.iter().flat_map(|g| [&g.0, &g.1])).chain(d.born.iter().map(|b| &b.cub)).chain(&run.spoils.kin).chain(&run.killer).chain(run.beasts.iter().map(|b| &b.0)).collect(),
        _ => run.wood.iter().chain(run.beasts.iter().map(|b| &b.0)).chain(&run.camp.den).collect(),
    };
    // Those who are in no pack any more.
    let gone = match &run.stage {
        Stage::Mercy => vec![run.hart()],
        Stage::Relic(_) => run.trophy.clone().into_iter().collect(),
        Stage::End(false) => run.killer.as_ref().map_or(vec![], |k| pages::lineage(&run.tree, k)),
        _ => vec![],
    };
    all.into_iter().chain(&gone).map(|h| wear(h, art).0).chain([hero_sheet(run.hero.class)]).collect()
}
/// The ground of a hunt and everything that can stand on it.
fn ground(b: &Board) -> Vec<String> {
    let here = battle::place(b);
    let kit = std::fs::read_dir(crate::assets().join("kit")).into_iter().flatten().flatten().filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".png")?.to_string()));
    let mut all: Vec<String> = kit.filter(|n| n.starts_with(here.land) && !n.contains("plate")).map(|n| format!("kit/{n}")).collect();
    all.push(here.plate.into());
    // The portrait beside your hit points.
    all.push("art/lineages".into());
    all
}
/// What the page after this one will show.
fn ahead(g: &Game, art: &Art) -> Vec<String> {
    let fields = |all: &[&str]| all.iter().map(|n| format!("fields/{n}")).collect::<Vec<_>>();
    let folk = |kinds: &[&str]| village::FACES.iter().flat_map(|n| kinds.iter().map(move |k| format!("folk/{n}{k}"))).collect::<Vec<_>>();
    let home = || {
        let props = ["straw", "cart", "soup", "den-1", "market-1", "forge-1", "tower-1"];
        [folk(&["-figure", "-large"]), props.map(|n| format!("village/{n}")).to_vec(), fields(&["village", "in-den", "in-market", "in-forge", "wood"])].concat()
    };
    match (g.page, g.run()) {
        (Page::Farewell(_), Some(r)) => [cast(r, art), r.fight().map_or(vec![], |f| ground(&f.board))].concat(),
        (Page::Title, Some(r)) if g.save.begun && g.alive() => match &r.stage {
            Stage::Fight(f) => [cast(r, art), ground(&f.board)].concat(),
            _ => [cast(r, art), home()].concat(),
        },
        (Page::Title | Page::Story(_), _) => [if g.save.begun { vec![] } else { STORY.map(|s| format!("fields/{}", s.0)).to_vec() }, fields(&["ridge"]), CLASSES.map(hero_sheet).to_vec()].concat(),
        (Page::Heroes, _) => {
            // Any of them can be there on the first night, and Mina's own is one of three.
            let first = BODIES.map(|b| wear(&Hunter::new(0, b, None), art).0);
            let hers = (0..3).map(|seed| wear(&minas(seed, &mut 0), art).0);
            [fields(&["stones"]), folk(&["-figure", "-large"]), first.into_iter().chain(hers).collect()].concat()
        }
        (Page::Run, Some(r)) => match &r.stage {
            Stage::Home => r.roads.iter().flat_map(|r| ground(&r.board)).collect(),
            // The Hart falls: what comes then is quick.
            Stage::Fight(f) if f.board.goal == Goal::Hart => fields(&["end-mercy", "end-dawn", "end-dark"]),
            Stage::Fight(_) => fields(&["wood"]),
            Stage::Dusk(_) => [home(), PAGES.get(r.pages).filter(|_| r.page_due).map(|p| format!("fields/{}", p.0)).into_iter().collect()].concat(),
            _ => home(),
        },
        _ => vec![],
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
    let haste = hands.left && (g.show.as_ref().is_some_and(|s| s.busy()) || g.page == Page::Run && g.run().is_some_and(|r| matches!(r.stage, Stage::Dusk(_))));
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
    match g.page {
        Page::Title => pages::title(&mut page, g),
        Page::Story(i) => pages::story(&mut page, g, i),
        Page::Farewell(i) => pages::farewell(&mut page, g, i),
        Page::Heroes => pages::heroes(&mut page, g),
        Page::Run => match g.run().map(|r| &r.stage) {
            Some(Stage::Fight(f)) => battle::draw(&mut page, g, f),
            Some(Stage::Dusk(d)) => night::draw(&mut page, g, d),
            Some(Stage::Cards(c)) => pages::cards(&mut page, g, c),
            Some(Stage::Relic(r)) => pages::relic(&mut page, g, r),
            Some(Stage::Home) => match g.place {
                Place::Village => village::village(&mut page, g),
                Place::Den => village::den(&mut page, g),
                Place::Market => village::market(&mut page, g),
                Place::Forge => village::forge(&mut page, g),
                Place::Roads => village::roads(&mut page, g),
            },
            Some(Stage::Page(i)) => pages::diary(&mut page, g, *i),
            Some(Stage::Mercy) => pages::mercy(&mut page, g),
            Some(Stage::End(won)) => pages::end(&mut page, g, *won),
            None => pages::title(&mut page, g),
        },
    }
    let note = notes::now(g);
    if g.noted.0 != note.as_ref().map(|n| n.key) { g.noted = (note.as_ref().map(|n| n.key), g.now) }
    if let Some(n) = &note { notes::draw(&mut page, g, n) }
    match g.menu {
        Some(m) => pages::menu(&mut page, g, m),
        None => {}
    }
    // After a click the board has changed under a mouse that hasn't moved. That is no wish yet.
    if g.pressed.is_some_and(|p| p.distance(at) > 12.) || g.fight().is_none() {
        g.pressed = None;
    }
    let still = g.pressed.is_some();
    let hot = page.hot.filter(|c| hands.focused && !(still && matches!(c, Cmd::Walk(_) | Cmd::No(_))));
    if let Some((why, t)) = &g.refusal {
        // Said in the place of the tooltip, so neither hides the other.
        page.tip = None;
        let (y, a) = (728. - 14. * ease(t * 4.), 1. - span(*t, 1.1 + why.len() as f32 * 0.02, 0.5));
        for _ in 0..2 { page.pic("gen/glow", 800., y, why.len() as f32 * 18. + 260., 170., INK, 0.8 * a) }
        page.loud(800., y, 26., MILK, a, why);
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
    // This page has asked for its paintings. Now those of the next one, so that they hang there when it opens.
    if fresh { for n in ahead(g, art) { art.get(&n); } }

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
        if g.idle() && (end || p.distance(at) < 12. && hot.is_some()) {
            // A turn that hurts ends only when you have seen it.
            click = click.or(if end { (g.omen.loss < 1 && !g.omen.dead).then_some(Cmd::End) } else { hot.filter(|c| matches!(c, Cmd::Walk(_) | Cmd::Use(..) | Cmd::Aim(_)) || *c == Cmd::End && g.omen.loss < 1 && !g.omen.dead) });
            g.early = None;
        }
    }
    let back = hands.right_hit.then(|| g.back()).flatten();
    if matches!(click, Some(Cmd::Walk(_) | Cmd::Use(..))) {
        g.pressed = Some(at);
    }
    // The way down is open: a click takes it.
    if hands.left_hit && let Some(o) = g.show.as_mut().and_then(|s| s.over.as_mut()).filter(|o| o.1 > 0.7) {
        o.1 = 99.;
    }
    // A click also ends a look at something you have seen by now.
    if (hands.left_hit || hands.just_pressed(KeyCode::Space)) && let Some(s) = &mut g.show { s.skip() }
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

