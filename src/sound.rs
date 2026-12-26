use crate::{game::{Game, Page}, show::Cue, village::Place};
use nights_rules::{Body, Fight, Goal, Hunter, Outcome, Stage};
use std::collections::HashMap;

const LANDS: [&str; 4] = ["hollow", "grotto", "frost", "brink"];
/// Seconds of quiet between two pieces, for one piece to melt into the next, and until you hear from far away again.
const BREATH: f32 = 7.;
const MELT: f32 = 2.6;
const FAR: f32 = 11.;
/// How loud the music, the air and a blow play at their loudest.
const MUSIC: f32 = 0.42;
const AIR: f32 = 0.5;
const HIT: f32 = 0.64;
/// While one of these sounds, the music steps back for so many seconds.
const SOLO: [(&str, f32); 5] = [("born", 8.), ("zafer", 3.), ("triumph", 10.), ("fall", 11.), ("evolve", 3.)];

#[derive(Clone, Copy)]
pub enum Mood {
    Hurt,
    Call,
    Happy,
}
/// What `h` says, and how high its own voice is: you know a beast by it.
pub fn voice(h: &Hunter, m: Mood) -> (&'static str, f32) {
    let name = match h.body {
        Body::Fox => ["fox-hurt", "fox-call", "fox-happy"],
        Body::Shell => ["shell-hurt", "shell-call", "shell-happy"],
        Body::Moth => ["moth-hurt", "moth-call", "moth-happy"],
        Body::Boar => ["boar-hurt", "boar-call", "boar-happy"],
        Body::Toad => ["toad-hurt", "toad-call", "toad-happy"],
        Body::Newt => ["newt-hurt", "newt-call", "newt-happy"],
        Body::Hart => ["hart-hurt", "hart-call", "hart-happy"],
    }[m as usize];
    (name, [1.22, 1., 0.86][h.stage()] * (0.94 + 0.12 * (h.id % 100 * 37 % 100) as f32 / 100.))
}

/// The pieces for where you are. Several take turns. In a fight there is a calm one and one for danger.
fn pieces(g: &Game, hot: bool) -> &'static [&'static str] {
    let Some(run) = g.run().filter(|_| g.page == Page::Run) else { return &["music-title"] };
    let two = |calm, danger| if hot { danger } else { calm };
    match &run.stage {
        Stage::End(true) => &["music-won"],
        Stage::End(false) => &["music-lost"],
        Stage::Home => &["music-home", "music-home-2", "music-home-3"],
        Stage::Dusk(_) => &["music-dusk"],
        // It kneels, and its piece plays on without the danger.
        Stage::Mercy => &["music-hart"],
        // The violin is alone.
        Stage::Fight(_) if g.show.as_ref().is_some_and(|s| s.over.is_some_and(|o| o.0 == Outcome::Dead)) => &[],
        Stage::Fight(f) => match (f.board.goal, f.board.place) {
            (Goal::Elder, _) => &["music-elder"],
            (Goal::Hart, _) => two(&["music-hart"], &["music-hart-hot"]),
            (_, 0) => two(&["music-hollow"], &["music-hollow-hot"]),
            (_, 1) => two(&["music-grotto"], &["music-grotto-hot"]),
            (_, 2) => two(&["music-frost"], &["music-frost-hot"]),
            _ => two(&["music-brink"], &["music-brink-hot"]),
        },
        _ => &["music-trip", "music-trip-2"],
    }
}
/// The wind of the land, and what burns or howls on top of it.
fn airs(g: &Game) -> Vec<(&'static str, f32)> {
    let Some(run) = g.run().filter(|_| g.page == Page::Run) else { return vec![("air-dark", 0.6)] };
    let wind = |land: usize| ["air-hollow", "air-grotto", "air-frost", "air-brink"][land.min(3)];
    match &run.stage {
        Stage::Home => vec![("air-home", 1.), ("air-fire", if g.place == Place::Village { 0. } else { 0.5 })],
        Stage::End(won) => vec![(if *won { "air-dawn" } else { "air-dark" }, 0.8)],
        Stage::Fight(f) => {
            let fire = 0.7 * f.flames.len().min(3) as f32 / 3.;
            let dark = (f.turn - f.night + 1).clamp(0, 3) as f32 / 3.;
            vec![(wind(f.board.place), 1.), ("air-fire", fire), ("air-dark", dark)]
        }
        _ => vec![(wind(run.land()), 0.7)],
    }
}
/// Danger: little health, or the dark at the door. It has to get clearly better before the music believes it.
pub fn danger(f: &Fight, was: bool) -> bool {
    let low = if was { 0.6 } else { 0.45 };
    let dark = f.turn >= f.night;
    (f.hero.hp as f32) < f.hero.max_hp as f32 * low || dark
}
/// `name` in the land you stand in, or `name` as it is everywhere.
fn pick<'a>(kept: &'a mut HashMap<String, (usize, Vec<String>)>, name: &str, land: Option<&str>) -> Option<&'a str> {
    let here = land.map(|l| format!("{name}-{l}")).filter(|n| kept.contains_key(n));
    let (turn, all) = kept.get_mut(here.as_deref().unwrap_or(name))?;
    *turn += 1;
    all.get(*turn % all.len()).map(String::as_str)
}
/// Air and the music of a fight have no end. The other pieces are played to theirs.
fn runs_on(name: &str) -> bool {
    !name.starts_with("music") || LANDS.iter().chain(&["elder", "hart"]).any(|p| name.contains(p))
}
fn calm(name: &str) -> &str {
    name.trim_end_matches("-hot")
}
fn short(file: &str) -> bool {
    !file.starts_with("music-") && !file.starts_with("air-")
}
/// "step-frost-3.wav" is one of the takes of "step-frost".
fn stem(file: &str) -> &str {
    let file = file.split('.').next().unwrap();
    file.rsplit_once('-').filter(|(_, n)| n.parse::<u8>().is_ok()).map_or(file, |(s, _)| s)
}

/// What plays under everything: music, air, and your heart.
pub struct Loop {
    /// The engine knows it by this.
    pub id: u32,
    pub name: &'static str,
    /// From silence to full, 0 to 1.
    level: f32,
    /// How loud full is.
    loud: f32,
    pub volume: f32,
    pub paused: bool,
    /// It begins again by itself.
    pub round: bool,
    /// Its end has been heard.
    pub over: bool,
}
/// A short sound: the file, how loud, and how fast.
pub struct Once {
    pub file: String,
    pub volume: f32,
    pub speed: f32,
}
pub struct Ear {
    /// Every short sound with its takes, and which take was the last.
    kept: HashMap<String, (usize, Vec<String>)>,
    pub playing: Vec<Loop>,
    next: u32,
    /// Which piece of a set is on, by the first of the set.
    turn: HashMap<&'static str, usize>,
    quiet: f32,
    set: &'static str,
    hot: bool,
    /// Seconds the music still has to step back, and how far it has.
    solo: f32,
    back: f32,
    far: f32,
}
impl Ear {
    pub fn new() -> Self {
        let mut files: Vec<String> = std::fs::read_dir(crate::assets().join("audio")).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| short(n)).collect();
        files.sort();
        let mut kept: HashMap<String, (usize, Vec<String>)> = HashMap::new();
        for n in files {
            kept.entry(stem(&n).into()).or_default().1.push(n.split('.').next().unwrap().into());
        }
        Self { kept, playing: vec![], next: 0, turn: HashMap::new(), quiet: 0., set: "", hot: false, solo: 0., back: 1., far: FAR }
    }
}
pub fn play(g: &mut Game, ear: &mut Ear, dt: f32) -> Vec<Once> {
    let dt = dt.min(0.1);
    let fight = g.fight().filter(|_| g.page == Page::Run);
    // The rules know how the night ends before you have seen it. The music doesn't tell.
    if !g.show.as_ref().is_some_and(|s| s.busy()) {
        ear.hot = fight.is_some_and(|f| danger(f, ear.hot));
    }
    let land = fight.map(|f| LANDS[f.board.place.min(3)]);
    // Ending the turn now would kill you. You hear that before you read it.
    let heart = g.save.sound && g.omen.dead && g.idle();

    // ---- what should sound now
    let set = if g.save.music { pieces(g, ear.hot) } else { &[] };
    let mut wanted: Vec<(&'static str, f32)> = vec![];
    if let Some(&first) = set.first() {
        if ear.set != first {
            (ear.set, ear.quiet) = (first, 0.);
        }
        let turn = ear.turn.entry(first).or_default();
        let name = set[*turn % set.len()];
        if ear.playing.iter().any(|l| l.name == name && l.over) {
            *turn += 1;
            ear.quiet = BREATH;
        }
        ear.quiet -= dt;
        if ear.quiet <= 0. || ear.playing.iter().any(|l| l.name == name) {
            wanted.push((name, MUSIC));
        }
    }
    if g.save.sound {
        wanted.extend(airs(g).into_iter().filter(|a| a.1 > 0.).map(|a| (a.0, a.1 * AIR)));
    }
    if heart {
        wanted.push(("heart", HIT));
    }
    ear.solo -= dt;
    let back = if ear.solo > 0. { 0.2 } else if heart { 0.45 } else { 1. };
    ear.back += (back - ear.back) * (1. - (-dt * 3.).exp());

    let mut playing = std::mem::take(&mut ear.playing);
    playing.retain_mut(|l| {
        let goal = wanted.iter().position(|w| w.0 == l.name).map(|i| wanted.swap_remove(i).1);
        let fast = if l.name == "heart" { 4. } else { 1. };
        l.level = (l.level + if goal.is_some() { dt } else { -dt } * fast / MELT).clamp(0., 1.);
        if let Some(loud) = goal {
            l.loud += (loud - l.loud) * (1. - (-dt * 1.5).exp());
        }
        let song = l.name.starts_with("music");
        l.volume = (l.level * std::f32::consts::FRAC_PI_2).sin() * l.loud * if song { ear.back } else { 1. };
        // A piece waits and goes on where it was, but a new fight starts its music anew.
        l.paused = l.level == 0. && goal.is_none();
        !l.over && (!l.paused || song && (!runs_on(l.name) || calm(l.name) == set.first().map_or("", |n| calm(n))))
    });
    for (name, loud) in wanted {
        ear.next += 1;
        playing.push(Loop { id: ear.next, name, level: 0., loud, volume: 0., paused: false, round: runs_on(name), over: false });
    }
    ear.playing = playing;

    // ---- what sounds once
    let on = g.save.sound;
    let mut due: Vec<Cue> = std::mem::take(&mut g.sounds).into_iter().map(|s| (s, 0.5, 1.)).collect();
    due.append(&mut g.cues);
    // An owl, a stone, ice that cracks: something lives out there while you think.
    let out = land.is_some() || g.page == Page::Run && g.run().is_some_and(|r| matches!(r.stage, Stage::Home));
    ear.far -= dt;
    if out && ear.far <= 0. {
        let k = (g.now * 7.31).fract();
        due.push((if land.is_some() { "far" } else { "far-home" }, 0.35 + 0.3 * k, 0.92 + 0.16 * k));
        ear.far = FAR * (1. + 1.6 * k);
    }
    // The same sound twice in one frame is one sound, the louder one.
    due.sort_by(|a, b| a.0.cmp(b.0).then(b.1.total_cmp(&a.1)));
    due.dedup_by_key(|c| c.0);
    // A crowd of sounds in one moment is as loud as one great blow, not louder.
    let room = HIT * (1.1 / due.iter().map(|c| c.1).sum::<f32>()).min(1.);
    let mut heard = vec![];
    for (name, loud, speed) in due.into_iter().filter(|_| on) {
        if let Some(s) = SOLO.iter().find(|s| s.0 == name) {
            ear.solo = s.1;
        }
        heard.extend(pick(&mut ear.kept, name, land).map(|file| Once { file: file.into(), volume: loud * room, speed }));
    }
    heard
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    fn files() -> Vec<String> {
        std::fs::read_dir(crate::assets().join("audio")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect()
    }
    fn decode(name: &str, bytes: Vec<u8>) -> (u32, usize, Vec<f32>) {
        let file = std::io::Cursor::new(bytes);
        if name.ends_with(".wav") {
            let mut w = hound::WavReader::new(file).unwrap();
            let s = w.spec();
            let top = (1u32 << (s.bits_per_sample - 1)) as f32;
            let all = if s.sample_format == hound::SampleFormat::Float { w.samples::<f32>().map(|v| v.unwrap()).collect() } else { w.samples::<i32>().map(|v| v.unwrap() as f32 / top).collect() };
            return (s.sample_rate, s.channels as usize, all);
        }
        let mut o = lewton::inside_ogg::OggStreamReader::new(file).unwrap();
        let mut all = vec![];
        while let Some(p) = o.read_dec_packet_itl().unwrap() { all.extend(p.iter().map(|&v| v as f32 / 32768.)) }
        (o.ident_hdr.audio_sample_rate, o.ident_hdr.audio_channels as usize, all)
    }
    /// A sound that is asked for and isn't there would simply stay silent. Nobody would ever tell us.
    #[test]
    fn every_sound_the_game_asks_for_is_there() {
        let files = files();
        let all: HashSet<&str> = files.iter().map(|f| if short(f) { stem(f) } else { f.strip_suffix(".ogg").unwrap() }).collect();
        let quoted = |line: &'static str| line.split('"').skip(1).step_by(2);
        let source = [include_str!("show.rs"), include_str!("show/scene.rs"), include_str!("game.rs"), include_str!("town.rs")].into_iter().flat_map(str::lines);
        let cues = source.filter(|l| ["cue(", "sounds.push", ".tend(", "cues.push", "=> Some(\""].iter().any(|c| l.contains(c))).flat_map(quoted);
        let night = include_str!("night.rs").split("pub fn cues").nth(1).unwrap().split("\n}").next().unwrap().lines().flat_map(quoted);
        let mine = include_str!("sound.rs").split("mod tests").next().unwrap().lines().filter(|l| ["=> [\"", "music-", "air-", "SOLO: "].iter().any(|c| l.contains(c))).flat_map(quoted);
        let missing: Vec<&str> = cues.chain(night).chain(mine).chain(["heart", "far-home", "far-hollow", "far-grotto", "far-frost", "far-brink"]).filter(|n| !n.is_empty() && !n.contains([' ', '.']) && !n.ends_with('-') && !all.contains(n)).collect();
        assert!(missing.is_empty(), "no file for {missing:?}");
    }
    /// Whatever the wood does to you or with you, you hear it.
    #[test]
    fn nothing_big_happens_in_silence() {
        let source = [include_str!("show.rs"), include_str!("show/scene.rs")].concat();
        for e in ["Rear", "Great", "Come", "Glance", "Rouse", "Dark"] {
            let arms: Vec<&str> = source.split(&format!("\n            Event::{e}(")).skip(1).map(|a| a.split("\n            Event::").next().unwrap()).collect();
            assert!(arms.iter().any(|a| a.contains("cue(") || a.contains("cry(")), "{e}");
        }
    }
    /// The engine gives up on the whole game over one file it can't read. A loop whose end doesn't fit its start clicks, for ever.
    #[test]
    fn every_file_can_be_played_and_no_loop_clicks() {
        let files = files();
        let sizes = &std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for part in files.chunks(files.len().div_ceil(4)) {
                s.spawn(move || {
                    for f in part {
                        let bytes = std::fs::read(crate::assets().join("audio").join(f)).unwrap();
                        sizes.fetch_add(bytes.len(), std::sync::atomic::Ordering::Relaxed);
                        let (rate, wide, sound) = decode(f, bytes);
                        assert_eq!(rate, 44100, "{f}");
                        let all: Vec<f32> = sound.into_iter().step_by(wide).collect();
                        let (a, b) = (all[0], all[all.len() - 1]);
                        if short(f) || !runs_on(stem(f)) {
                            assert!(a.abs() < 0.02 && b.abs() < 0.02, "{f} starts at {a} and ends at {b}");
                        } else {
                            let near = 22050.min(all.len() / 2);
                            let usual = all[..near].windows(2).chain(all[all.len() - near..].windows(2)).map(|w| (w[0] - w[1]).abs()).fold(0., f32::max);
                            assert!((a - b).abs() <= usual, "{f} jumps by {} where it begins again", (a - b).abs());
                        }
                    }
                });
            }
        });
        let all = sizes.load(std::sync::atomic::Ordering::Relaxed);
        assert!(all < 60_000_000, "{all} bytes of sound");
    }
    #[test]
    fn the_music_believes_in_danger_early_and_in_safety_late() {
        let mut f = nights_rules::Run::new(nights_rules::Class::Lal, 5).fight().unwrap().clone();
        f.board.goal = Goal::Stones;
        let mut at = |hp: i32, turn: i32, was| {
            (f.hero.hp, f.hero.max_hp, f.turn) = (hp, 100, turn);
            danger(&f, was)
        };
        assert_eq!([at(100, 1, false), at(50, 1, false), at(40, 1, false), at(50, 1, true), at(70, 1, true), at(100, 30, false)], [false, false, true, true, false, true]);
    }
    #[test]
    fn a_take_is_not_a_name() {
        assert_eq!(["step.wav", "step-2.wav", "step-frost.wav", "step-frost-3.wav"].map(stem), ["step", "step", "step-frost", "step-frost"]);
    }
}
