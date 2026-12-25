//! The whole game without a window: hands that know nothing, hands that only follow the notebook, and every page there is.
use crate::{game::*, kit::{Input, KeyCode}, notes::{self, Key}, paint::Art, sound, village::Place};
use nights_rules::*;
use std::path::PathBuf;

/// An empty folder of its own.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nights-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
fn hands(mouse: [f32; 2]) -> Input {
    Input { dt: 0.08, size: [1600., 900.], mouse, focused: true, ..Default::default() }
}
fn press(k: KeyCode) -> Input {
    Input { hit: 1 << k as u32, ..hands([-9999.; 2]) }
}
/// Paintings by name and size. Nobody listens to the threads that read them, so they stop.
fn art() -> Art {
    let mut art = Art::new();
    art.ready = std::sync::mpsc::channel().1;
    art
}
/// One frame as the engine asks for it, with nobody to look at it.
fn frame(g: &mut Game, art: &mut Art, ear: &mut sound::Ear, h: &Input) {
    let s = crate::game::frame(g, art, h);
    assert!(s.corners.iter().all(|c| c.at.iter().all(|v| v.is_finite())), "something is drawn nowhere");
    sound::play(g, ear, h.dt);
    (art.made, art.gone) = (vec![], vec![]);
}

/// Hands without a head: they click anywhere and press anything. The winter has to come to an end all the same, three times.
#[test]
fn a_monkey_plays_three_winters_with_every_hero() {
    std::thread::scope(|s| {
        for class in 0..3 {
            s.spawn(move || {
                let dir = folder(&format!("monkey-{class}"));
                let (mut g, mut art, mut ear) = (Game::open(dir.join("nights-14.json")), art(), sound::Ear::new());
                let mut dice = Dice(class as u64 + 1);
                let (mut ends, mut at, mut seen) = (0, [0.; 2], false);
                let mut n = 0;
                while ends < 3 {
                    n += 1;
                    assert!(n < 60_000, "stuck: {:?} {:?} after {ends} winters, hunt {:?}", g.page, g.menu, g.run().map(|r| r.hunt));
                    if dice.pick(3) == 0 { at = [dice.pick(1600) as f32, dice.pick(900) as f32] }
                    let mut h = hands(at);
                    match dice.pick(30) {
                        0..11 => h.left_hit = true,
                        11 => h.right_hit = true,
                        12 => h.look = true,
                        13 | 14 => h.hit = 1 << dice.pick(18),
                        15..19 => h.hit = 1 << KeyCode::Space as u32,
                        19 => h.left = true,
                        _ => {}
                    }
                    if g.page == Page::Heroes { g.save.hero = class }
                    // The second winter is already late, and it is hard to kill, so that it sees the Elder and the Hart.
                    if ends == 1 && let Some(r) = g.save.run.as_mut() {
                        r.falls = 0;
                        if r.at_home() { r.hunt = r.hunt.max(HUNTS - 5) }
                        if let Stage::Fight(f) = &mut r.stage && f.over.is_none() { f.hero.hp = f.hero.hp.max(12) }
                    }
                    frame(&mut g, &mut art, &mut ear, &h);
                    let end = g.page == Page::Run && g.run().is_some_and(|r| matches!(r.stage, Stage::End(_)));
                    ends += (end && !seen) as i32;
                    seen = end;
                    g.quit = false;
                }
                assert!(!g.unsaved);
                std::fs::remove_dir_all(dir).unwrap();
            });
        }
    });
}

/// Lets everything that moves come to rest.
fn rest(g: &mut Game) {
    for _ in 0..4000 {
        g.update(0.05);
        if !matches!(g.run().map(|r| &r.stage), Some(Stage::Fight(f)) if f.over.is_none()) || g.idle() && g.t > 6. { return }
    }
    panic!("the board never comes to rest");
}
/// Whoever does what the notebook says and nothing else, and from then on what it taught them, gets home alive and has learned how to hunt.
#[test]
fn the_notebook_teaches_every_hero_to_hunt() {
    for class in 0..3 {
        let (mut well, mut kills, mut bare) = (0, 0, 0);
        for seed in 0..40 {
            let dir = folder(&format!("notebook-{class}-{seed}"));
            let mut g = Game::open(dir.join("nights-14.json"));
            g.save.run = Some(Run::new(CLASSES[class], seed));
            g.command(Cmd::Skip);
            let mut first = vec![];
            rest(&mut g);
            for _ in 0..90 {
                let Some(f) = g.fight().filter(|f| f.over.is_none()) else { break };
                let note = notes::now(&g);
                if let Some(n) = &note {
                    let words = n.text.split_whitespace().count();
                    assert!(words <= 18, "{words} words: {}", n.text);
                    if first.last() != Some(&n.key) { first.push(n.key) }
                }
                let hit = notes::prey(f).map(|(u, _)| Cmd::Use(0, u.at)).filter(|_| f.ready(0));
                let c = match note.filter(|n| !n.read || f.quest == Quest::Won) {
                    Some(n) if n.key == Key::End as u8 => Cmd::End,
                    Some(n) if n.key == Key::Leave as u8 => Cmd::Leave,
                    Some(n) if let Some(h) = n.hex.filter(|&h| f.unit_at(h).is_none()) => Cmd::Walk(h),
                    // Off the red, strike, and end the turn.
                    _ if f.quest == Quest::Won => Cmd::Leave,
                    _ if f.ap <= 2 && let Some(h) = notes::way_out(f) => Cmd::Walk(h),
                    _ => hit.or(notes::way_out(f).map(Cmd::Walk)).or(notes::closer(f).filter(|_| f.ap > 1).map(Cmd::Walk)).unwrap_or(Cmd::End),
                };
                g.command(c);
                rest(&mut g);
            }
            // The last picture of the hunt, and home.
            for _ in 0..400 { if g.fight().is_some() { g.update(0.05) } }
            assert_eq!(first[..3], [Key::Step as u8, Key::End as u8, if first[2] == Key::Kill as u8 { Key::Kill } else { Key::Hit } as u8], "{:?} {seed}", CLASSES[class]);
            let core = [Key::Step, Key::End, Key::Hit].iter().all(|k| !k.new(&g));
            let home = g.run().is_some_and(|r| r.hunt == 2 && r.spoils.outcome == Some(Outcome::Goal));
            well += (core && home) as i32;
            // Now and then the pack itself brings the crowned one down.
            kills += !Key::Kill.new(&g) as i32;
            // The second hunt begins with the one that was born with an answer.
            g.save.learnt |= 1 << Key::Kill as u8;
            let run = g.save.run.as_mut().unwrap();
            while !run.at_home() { if let Stage::Cards(_) = run.stage { run.choose_card(0, 0) } else { run.proceed() } }
            g.command(Cmd::Road(0));
            rest(&mut g);
            // Whoever would fall where they stand is told once they have stepped away.
            if g.omen.dead && let Some(h) = g.fight().and_then(notes::way_out) {
                g.command(Cmd::Walk(h));
                rest(&mut g);
            }
            bare += notes::now(&g).is_some_and(|n| n.key == Key::Weak as u8) as i32;
            std::fs::remove_dir_all(dir).unwrap();
        }
        println!("{:?}: {well} home, {kills} with a kill of their own, {bare} meet a weak spot", CLASSES[class]);
        assert!(well >= 38 && kills >= 24 && bare >= 34, "{:?}: only {well}, {kills} and {bare} of 40", CLASSES[class]);
    }
}

/// A hunt that went well, without the hunting.
fn win(r: &mut Run) {
    let Stage::Fight(f) = &mut r.stage else { panic!("no hunt") };
    let foes: Vec<Unit> = f.units.extract_if(.., |u| u.foe()).collect();
    f.dead.extend(foes.into_iter().enumerate().skip(1).map(|(i, u)| (u.hunter, WAYS[i % 6])));
    (f.quest, f.over) = (Quest::Won, Some(Outcome::Goal));
    f.hero.xp += 8;
    r.leave();
}
/// A whole winter, stored on every page, read again, looked at from every side and left.
#[test]
fn every_page_of_a_winter_opens_from_its_save_and_can_be_left() {
    std::thread::scope(|s| {
        for class in CLASSES {
            s.spawn(move || {
                let dir = folder(&format!("pages-{class:?}"));
                let path = dir.join("nights-14.json");
                let (mut art, mut ear) = (art(), sound::Ear::new());
                let mut run = Run::new(class, 11);
                let mut seen = std::collections::HashSet::new();
                for _ in 0..400 {
                    let mut g = Game::open(path.clone());
                    g.save.run = Some(run.clone());
                    g.save.begun = true;
                    g.command(Cmd::Sound);
                    let mut g = Game::open(path.clone());
                    assert_eq!(serde_json::to_string(&g.run()).unwrap(), serde_json::to_string(&Some(&run)).unwrap());
                    g.command(Cmd::Resume);
                    assert!(g.page == Page::Run);
                    let mut look = |g: &mut Game, h: &Input| frame(g, &mut art, &mut ear, h);
                    let points = |n: usize| (0..n).map(|i| hands([(i * 397 % 1600) as f32, (i * 211 % 900) as f32]));
                    points(16).for_each(|h| look(&mut g, &h));
                    if g.run().unwrap().at_home() {
                        for p in [Place::Den, Place::Market, Place::Forge, Place::Roads] {
                            g.command(Cmd::Place(p));
                            points(12).for_each(|h| look(&mut g, &h));
                            // Escape goes back to the village and opens nothing.
                            look(&mut g, &press(KeyCode::Escape));
                            assert!(g.place == Place::Village && g.menu.is_none(), "no way out of {p:?}");
                        }
                    }
                    for m in [Menu::Pause, Menu::Help, Menu::Bury, Menu::Swap(0)] {
                        g.command(Cmd::Open(m));
                        look(&mut g, &hands([800., 450.]));
                        look(&mut g, &Input { right_hit: true, ..hands([5., 5.]) });
                        assert!(g.menu.is_none(), "no way out of {m:?}");
                    }
                    seen.insert(match &run.stage { Stage::Fight(_) => 0, Stage::Dusk(_) => 1, Stage::Cards(_) => 2, Stage::Relic(_) => 3, Stage::Home => 4, Stage::Page(_) => 5, Stage::Mercy => 6, Stage::End(_) => 7 });
                    match &run.stage {
                        Stage::Fight(_) => win(&mut run),
                        Stage::Cards(_) => run.choose_card(0, 0),
                        Stage::Relic(_) => run.choose_relic(0),
                        Stage::Home => run.go(run.hunt as usize % run.roads.len()),
                        Stage::Mercy => run.judge(class == Class::Lal),
                        Stage::End(_) => break,
                        _ => run.proceed(),
                    }
                }
                assert_eq!((seen.len(), run.hunt), (8, HUNTS), "a page was never seen");
                std::fs::remove_dir_all(dir).unwrap();
            });
        }
    });
}

#[test]
fn a_winter_survives_the_disk_and_nothing_you_had_is_written_over() {
    let dir = folder("disk");
    let path = dir.join("nights-14.json");
    let kept = |n: i32| path.with_extension(format!("unread-{n}.json"));
    let mut g = Game::open(path.clone());
    g.save.run = Some(Run::new(Class::Saye, 5));
    g.save.wins = 3;
    g.command(Cmd::End);
    let good = std::fs::read(&path).unwrap();
    let back = Game::open(path.clone());
    assert_eq!((serde_json::to_vec(&back.save).unwrap() == good, back.fight().unwrap().turn), (true, 2));
    // The power went out while it was written: half a file, or none.
    for (n, half) in [&good[..good.len() / 2], b"", b"null", b"{\"version\":99}"].into_iter().enumerate() {
        std::fs::write(&path, half).unwrap();
        let g = Game::open(path.clone());
        assert!(g.run().is_none() && !g.save.begun);
        assert_eq!(std::fs::read(kept(n as i32 + 1)).unwrap(), half);
    }
    // Only the winter makes no sense: it is kept aside, and what you have won stays.
    let broken: [fn(&mut Run); 6] = [
        |r| r.hunt = 77,
        |r| r.road = None,
        |r| r.stage = Stage::Cards(vec![]),
        |r| r.stage = Stage::Page(99),
        |r| r.stage = Stage::Home,
        |r| if let Stage::Fight(f) = &mut r.stage { f.at = Hex(40, 2) },
    ];
    for (n, harm) in broken.into_iter().enumerate() {
        std::fs::write(&path, &good).unwrap();
        let mut g = Game::open(path.clone());
        harm(g.save.run.as_mut().unwrap());
        g.command(Cmd::Sound);
        let g = Game::open(path.clone());
        assert_eq!((g.run().is_none(), g.save.wins), (true, 3), "harm {n}");
        assert!(kept(n as i32 + 5).exists() && Game::open(path.clone()).save.wins == 3);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn older_versions_hand_on_their_settings_and_stay_as_they_are() {
    let dir = folder("older");
    let old: [(&str, &[u8]); 2] = [("nights-9.json", br#"{"version":9,"sound":true,"wins":1,"hero":1}"#), ("nights-13.json", br#"{"version":13,"sound":false,"still":true,"wins":2,"hero":9,"run":{"night":4}}"#)];
    for (n, text) in old { std::fs::write(dir.join(n), text).unwrap() }
    let mut g = Game::open(dir.join("nights-14.json"));
    assert_eq!((g.save.sound, g.save.music, g.save.still, g.save.wins, g.save.hero, g.save.learnt, g.run().is_none()), (false, true, true, 2, 2, 0, true));
    g.command(Cmd::Music);
    for (n, text) in old { assert_eq!(std::fs::read(dir.join(n)).unwrap(), text) }
    std::fs::remove_dir_all(dir).unwrap();
}

/// What stands over End turn is a promise.
#[test]
fn the_omen_comes_true() {
    for seed in 0..60 {
        let mut run = Run::new(CLASSES[seed as usize % 3], seed);
        for hunt in 1..6 {
            for _ in 0..8 {
                let Some(f) = run.fight().filter(|f| f.over.is_none()) else { break };
                let (o, hp) = (Omen::read(f), f.hero.hp);
                run.act(Act::End).unwrap();
                let f = run.fight().unwrap();
                assert_eq!((hp - f.hero.hp, f.over == Some(Outcome::Dead)), (o.loss, o.dead), "seed {seed} hunt {hunt}");
            }
            if run.fight().is_some_and(|f| f.over.is_some()) { break }
            win(&mut run);
            while !run.at_home() {
                match run.stage { Stage::Cards(_) => run.choose_card(0, 0), Stage::Relic(_) => run.choose_relic(0), _ => run.proceed() }
            }
            run.go(0);
        }
    }
}
