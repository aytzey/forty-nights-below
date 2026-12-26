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
fn meant(f: &Fight, c: Cmd) -> Act {
    match c { Cmd::Walk(h) => Act::Walk(h), Cmd::Use(i, h) => deed(f, i, h), _ => Act::End }
}
/// What ending the turn costs after `a`, a fall more than anything.
fn price(f: &Fight, a: Option<Act>) -> i32 {
    let then = a.map_or_else(|| f.clone(), |a| f.after(a).unwrap());
    let o = Omen::read(&then);
    f.hero.hp - then.hero.hp + o.loss + 99 * o.dead as i32
}
/// How well a turn that ends here goes, as the signs on the board tell it: what it costs you, what it costs them, and how far you are from what you came for.
fn worth(f: &Fight) -> i32 {
    let (o, theirs) = (Omen::read(f), f.units.iter().filter(|u| u.foe()).map(|u| u.hp).sum::<i32>());
    let friend = |id: u32| f.unit(id).is_some_and(|u| u.friend);
    let turned: i32 = o.hurt.iter().map(|(&id, &n)| if friend(id) { -n } else { n }).sum();
    let site = f.next_site().filter(|_| matches!(f.board.goal, Goal::Cage | Goal::Lanterns)).map_or(0, |s| s.dist(f.at));
    let won = (f.quest == Quest::Won || o.done) as i32;
    9 * (f.hero.hp - o.loss) - 400 * (o.dead || f.over == Some(Outcome::Dead)) as i32 + 4 * (turned - theirs) + 12 * f.dead.len() as i32 + 30 * (f.lit.iter().filter(|l| **l).count() + o.breaks.len()) as i32 - 2 * site + 300 * won
}
/// Hands that do what the notebook says. Where it says nothing they do what looks best on the board, one thing at a time.
/// Every line they saw, once.
fn follow(g: &mut Game) -> Vec<u8> {
    let mut seen = vec![];
    rest(g);
    for _ in 0..140 {
        let Some(f) = g.fight().filter(|f| f.over.is_none()) else { break };
        let note = notes::now(g);
        if let Some(n) = &note {
            let words = n.text.split_whitespace().count();
            assert!(words <= 18, "{words} words: {}", n.text);
            if !seen.contains(&n.key) { seen.push(n.key) }
        }
        let best = || {
            let mut all: Vec<Cmd> = f.reach().into_iter().map(|r| Cmd::Walk(r.0)).collect();
            all.extend((0..2).filter(|&i| f.ready(i)).flat_map(|i| f.targets(i).into_iter().map(move |h| Cmd::Use(i, h))));
            all.extend(f.units.iter().filter(|u| u.friend).enumerate().flat_map(|(i, u)| f.sends(u.id()).into_iter().map(move |h| Cmd::Use(BEAST + i, h))));
            all.into_iter().filter_map(|c| Some((worth(&f.after(meant(f, c))?), c))).filter(|k| k.0 > worth(f)).max_by_key(|k| k.0).map_or(Cmd::End, |k| k.1)
        };
        let c = match &note {
            _ if f.leaves() => Cmd::Leave,
            Some(n) if n.key == Key::End as u8 => Cmd::End,
            Some(n) if n.key == Key::Hit as u8 || n.key == Key::Kill as u8 || n.key == Key::Step as u8 || n.key == Key::Crown as u8 && !n.read => {
                let h = n.hex.unwrap();
                if f.unit_at(h).is_some() { Cmd::Use(0, h) } else { Cmd::Walk(h) }
            }
            _ => best(),
        };
        // She never sends you into anything worse than staying where you are.
        if let Some(n) = note.as_ref().filter(|n| !n.read && matches!(c, Cmd::Walk(h) | Cmd::Use(0, h) if n.hex == Some(h))) {
            assert!(price(f, Some(meant(f, c))) <= price(f, None), "{:?} turn {}: {}", f.hero.class, f.turn, n.text);
        }
        if let Some(n) = note.filter(|n| n.read) { g.command(Cmd::Learn(n.key)) }
        g.command(c);
        g.now += 1.;
        rest(g);
    }
    // The last picture of the hunt, and home.
    for _ in 0..400 { if g.fight().is_some() { g.update(0.05) } }
    seen
}
/// Whoever does what the notebook says gets home from the first two hunts with what they came for, and has learned how to hunt.
#[test]
fn the_notebook_teaches_every_hero_to_hunt() {
    for class in 0..3 {
        let (mut well, mut kills, mut bare, mut again, mut lost) = (0, 0, 0, 0, 0);
        for seed in 0..40 {
            let dir = folder(&format!("notebook-{class}-{seed}"));
            let mut g = Game::open(dir.join("nights-14.json"));
            g.save.run = Some(Run::new(CLASSES[class], seed));
            g.command(Cmd::Skip);
            let hp = g.run().unwrap().hero.hp;
            let first = follow(&mut g);
            assert_eq!(first[..2], [Key::Step as u8, Key::End as u8], "{:?} {seed}", CLASSES[class]);
            let home = |g: &Game, hunt: i32| g.run().is_some_and(|r| r.hunt == hunt && r.spoils.outcome == Some(Outcome::Goal));
            well += ([Key::Step, Key::End, Key::Hit].iter().all(|k| !k.new(&g)) && home(&g, 2)) as i32;
            lost += hp - g.run().unwrap().hero.hp;
            // Now and then the pack itself brings the crowned one down.
            kills += !Key::Kill.new(&g) as i32;
            // The second hunt begins with the one that was born with an answer.
            let run = g.save.run.as_mut().unwrap();
            while !run.at_home() { if let Stage::Cards(_) = run.stage { run.choose_card(0, 0) } else { run.proceed() } }
            g.command(Cmd::Road(0));
            bare += follow(&mut g).contains(&(Key::Weak as u8)) as i32;
            again += home(&g, 3) as i32;
            std::fs::remove_dir_all(dir).unwrap();
        }
        println!("{:?}: {well} home, {kills} with a kill of their own, {bare} meet a beast they taught, {again} home again, {lost} HP lost", CLASSES[class]);
        assert!(well >= 38 && kills >= 24 && bare >= 38 && again >= 32 && lost < 60, "{:?}: only {well}, {kills}, {bare} and {again} of 40, {lost} HP lost", CLASSES[class]);
    }
}

/// One stray Space must not cost a turn or the winter.
#[test]
fn nobody_ends_a_winter_by_accident() {
    let dir = folder("space");
    let (mut g, mut art) = (Game::open(dir.join("nights-14.json")), art());
    // Red all around, and it would be the end.
    let mut run = Run::new(Class::Lal, 3);
    if let Stage::Fight(f) = &mut run.stage { f.hero.hp = 1 }
    g.save.run = Some(run);
    g.command(Cmd::Skip);
    let space = press(KeyCode::Space);
    let turn = |g: &Game| g.fight().map(|f| (f.turn, f.over));
    let mut look = |g: &mut Game, h: &Input| { crate::game::frame(g, &mut art, h); };
    // While the name of the hunt is up, nobody has seen the board yet.
    look(&mut g, &space);
    assert_eq!(turn(&g), Some((1, None)));
    rest(&mut g);
    assert!(g.omen.dead);
    look(&mut g, &space);
    look(&mut g, &space);
    assert!(turn(&g) == Some((1, None)) && g.refusal.is_some(), "the first press only asks, and a double press is one press");
    for _ in 0..8 { look(&mut g, &hands([20., 500.])) }
    look(&mut g, &space);
    assert_ne!(turn(&g), Some((1, None)), "whoever means it can");
    std::fs::remove_dir_all(dir).unwrap();
}
/// Space pressed while your last move still plays is remembered, but only if ending there costs you nothing. And whoever holds it sees the night faster.
#[test]
fn an_early_space_never_hurts() {
    for safe in [true, false] {
        let dir = folder(&format!("early-{safe}"));
        let (mut g, mut art) = (Game::open(dir.join("nights-14.json")), art());
        g.save.run = Some(Run::new(Class::Boran, 3));
        g.command(Cmd::Skip);
        rest(&mut g);
        let f = g.fight().unwrap();
        let all = f.reach().into_iter().map(|r| Cmd::Walk(r.0)).chain(f.targets(0).into_iter().map(|h| Cmd::Use(0, h)));
        let c = all.into_iter().find(|&c| (price(f, Some(meant(f, c))) == 0) == safe).unwrap();
        g.command(c);
        let mut look = |g: &mut Game, h: &Input| { crate::game::frame(g, &mut art, h); };
        look(&mut g, &press(KeyCode::Space));
        for _ in 0..40 { look(&mut g, &hands([20., 500.])) }
        assert_eq!(g.fight().unwrap().turn, 1 + safe as i32);
        std::fs::remove_dir_all(dir).unwrap();
    }
    let time = |held: bool| {
        let dir = folder(&format!("held-{held}"));
        let (mut g, mut art) = (Game::open(dir.join("nights-14.json")), art());
        g.save.run = Some(Run::new(Class::Boran, 3));
        g.command(Cmd::Skip);
        rest(&mut g);
        g.command(Cmd::End);
        let frames = (0..400).take_while(|_| { crate::game::frame(&mut g, &mut art, &Input { left: held, ..hands([20., 500.]) }); !g.idle() }).count();
        std::fs::remove_dir_all(dir).unwrap();
        frames
    };
    let (fast, slow) = (time(true), time(false));
    assert!(fast * 3 < slow * 2, "{fast} and {slow} frames");
}
/// What Mina writes about somebody is what the rules do to it, all winter long.
#[test]
fn the_notebook_tells_the_truth() {
    let mut read = 0;
    for seed in 0..60 {
        let mut run = Run::new(CLASSES[seed as usize % 3], seed);
        for _ in 1..HUNTS {
            let f = run.fight().unwrap();
            let mine = f.skills()[0].way();
            if let Some((u, text)) = notes::weak(f) {
                let (h, cure) = (&u.hunter, notes::cure(f, &u.hunter).unwrap());
                assert_eq!(["slide", "runs off"].iter().any(|w| text.contains(w)), h.takes(mine) == 0, "{text}");
                assert_eq!(text.contains("you taught it"), h.gift == Some(mine.gift()), "{text}");
                assert_eq!((h.takes(cure.0), text.contains("double")), (cure.1, cure.1 == 2), "{text}");
                read += 1;
            }
            win(&mut run);
            while !run.at_home() {
                match run.stage { Stage::Cards(_) => run.choose_card(0, 0), Stage::Relic(_) => run.choose_relic(0), _ => run.proceed() }
            }
            run.go(0);
        }
    }
    assert!(read > 600, "{read}");
}
/// One word for one thing, in everything you can read.
#[test]
fn the_game_has_one_word_for_one_thing() {
    let all = [include_str!("battle.rs"), include_str!("battle/air.rs"), include_str!("battle/hud.rs"), include_str!("game.rs"), include_str!("night.rs"), include_str!("notes.rs"), include_str!("pages.rs"), include_str!("show.rs"), include_str!("show/scene.rs"), include_str!("show/signs.rs"), include_str!("town.rs"), include_str!("village.rs"),
        include_str!("../rules/src/board.rs"), include_str!("../rules/src/camp.rs"), include_str!("../rules/src/fight.rs"), include_str!("../rules/src/hero.rs"), include_str!("../rules/src/item.rs"), include_str!("../rules/src/pack.rs"), include_str!("../rules/src/scene.rs")];
    for text in all.into_iter().flat_map(str::lines).filter(|l| !l.trim_start().starts_with("//")).flat_map(|l| l.split('"').skip(1).step_by(2)).filter(|t| !t.contains('/')) {
        let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
        assert!(!["AP", "energy", "Energy", "firepot", "Firepot", "enemy", "enemies"].iter().any(|w| words.contains(w)), "{text}");
        // The way home opens when it is done, not before.
        assert!(!text.contains("whenever you like") && !text.contains("when you like"), "{text}");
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
