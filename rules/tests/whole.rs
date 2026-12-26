//! Whole winters: what is promised comes true, everything ends, and the wood does what the game is about.
#[path = "common/bot.rs"]
#[allow(dead_code)]
mod bot;
#[path = "common/tables.rs"]
mod tables;
use bot::*;
use nights_rules::*;

fn text(x: &impl serde::Serialize) -> String {
    serde_json::to_string(x).unwrap()
}

/// Somebody who does anything that is legal, through every land, goal and scene. What the board shows for the night is what the night does.
#[test]
fn what_you_see_is_what_you_get() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let mut dice = Dice(seed);
        let mut run = Run::new(CLASSES[seed as usize % 3], seed);
        let mut steps = 0;
        while !matches!(run.stage, Stage::End(_)) {
            steps += 1;
            assert!(steps < 6000, "winter {seed} never ends");
            // Saved and loaded again at every step.
            let saved = text(&run);
            run = serde_json::from_str(&saved).unwrap();
            assert!(text(&run) == saved && run.sound());
            match run.stage.clone() {
                Stage::Fight(f) if f.over.is_some() => {
                    run.falls = 0;
                    run.leave();
                }
                Stage::Fight(f) => {
                    if f.turn == 1 { seen.extend([format!("land {}", run.land()), format!("{:?}", f.board.goal), format!("{:?}", f.play.as_ref().map(|p| p.scene))]) }
                    let all = moves(&f, Bot::Think);
                    if dice.pick(4) > 0 && !all.is_empty() {
                        run.act(all[dice.pick(all.len())]).unwrap();
                    } else {
                        let told = f.forecast();
                        let events = run.act(Act::End).unwrap();
                        assert_eq!(told.events, events);
                        let now = run.fight().unwrap();
                        assert!(text(&told.after).replace("\"hasty\":false", "") == text(now).replace("\"hasty\":false", ""));
                        assert_eq!(told.loss, f.hero.hp - now.hero.hp);
                    }
                }
                Stage::Dusk(_) | Stage::Page(_) => run.proceed(),
                Stage::Cards(c) => run.choose_card(dice.pick(c.len()), dice.pick(3)),
                Stage::Relic(r) => run.choose_relic(dice.pick(r.len())),
                Stage::Home => {
                    // Two hunts in a row never look alike.
                    assert!(run.road.as_ref().is_none_or(|last| run.roads.iter().all(|r| r.board.view != last.board.view)));
                    let i = dice.pick(run.roads.len());
                    if run.roads[i].goal != Goal::Elder && run.roads[i].goal != Goal::Hart { run.roads[i].scene = [None, Some(Scene::Wind), Some(Scene::Herd), Some(Scene::Sleeper)][dice.pick(4)] }
                    for t in TOOLS { if run.hero.tools.len() < POCKETS && dice.pick(3) == 0 { run.hero.tools.push(t) } }
                    run.go(i);
                }
                Stage::Mercy => run.judge(true),
                Stage::End(_) => {}
            }
        }
    }
    assert_eq!(seen.len(), 5 + 6 + 4, "{seen:?}");
}

/// You can always get where you have to go, and never start in a corner.
#[test]
fn every_board_is_fair() {
    for i in 0..4000 {
        let mut dice = Dice(i);
        let goal = [Goal::Alpha, Goal::Lanterns, Goal::Stones, Goal::Cage, Goal::Elder, Goal::Hart][dice.pick(6)];
        let b = Board::make(goal, dice.pick(9) as u8, dice.pick(5), &mut dice);
        let map = b.flood(b.start, false, |h| b.tile(h) == Tile::Thorn);
        assert!(b.sites.iter().all(|&s| map.steps(s).is_some()), "{b:?}");
        assert!(b.tiles.iter().filter(|&&t| t != Tile::Ground).count() >= 5, "a bare field: {b:?}");
        assert!(b.start.near().filter(|&h| b.tile(h) == Tile::Ground).count() >= 2, "{b:?}");
        assert!(Hex::all().filter(|&h| matches!(b.tile(h), Tile::Ground | Tile::Ice) && h.dist(b.start) > 3).count() >= 8, "room for the pack: {b:?}");
    }
}

/// However you hunt, no kind takes over the wood.
#[test]
fn no_kind_takes_over() {
    for t in many(12, Bot::Human, Rules::default(), HUNTS, None) {
        let most = BODIES.iter().map(|&b| t.run.wood.iter().filter(|h| h.body == b).count()).max().unwrap();
        assert!(most * 3 <= room(HUNTS) * 2, "{most} of a kind");
    }
}

/// docs/DESIGN.md says what the code does. When this fails: cargo run --release -p nights-rules --example tables
#[test]
fn the_design_is_true() {
    for t in tables::tables() { assert!(include_str!("../../docs/DESIGN.md").contains(&t), "out of date:\n{t}") }
}

/// Nothing sells for more than it costs, whatever you make of it first.
#[test]
fn no_deal_makes_you_rich() {
    for g in GIFTS { assert!(Good::Part(g, 1).worth() > PART_WORTH) }
    for i in Item::all() { assert!(Good::Item(i).worth() > PIECE * PART_WORTH) }
}

/// Nobody vanishes: when the den is full, whoever slept there longest goes back to the wood.
#[test]
fn a_full_den_frees_the_oldest() {
    let mut run = Run::new(CLASSES[0], 5);
    let friend = |id| Hunter { age: 1, ..Hunter::new(id, Body::Newt, None) };
    run.camp.den = (0..BEDS as u32).map(|i| friend(500 + i)).collect();
    let Stage::Fight(f) = &mut run.stage else { panic!() };
    f.tamed.push(friend(600));
    f.over = Some(Outcome::Goal);
    run.leave();
    assert_eq!(run.spoils.freed.iter().map(|h| h.id).collect::<Vec<_>>(), [500]);
    assert!(run.wood.iter().any(|h| h.id == 500) && run.camp.den.iter().any(|h| h.id == 600));
}

fn rate(all: &[Trip]) -> usize {
    100 * all.iter().filter(|t| t.won).count() / all.len()
}
fn of(all: &[Trip], c: Class) -> impl Iterator<Item = &Trip> {
    all.iter().filter(move |t| t.run.hero.class == c)
}
/// HP lost in a hunt once the wood has had time to answer.
fn blood(all: &[Trip], c: Class) -> f32 {
    let all: Vec<&Note> = of(all, c).flat_map(|t| &t.notes).filter(|n| n.hunt > 5).collect();
    all.iter().map(|n| n.lost).sum::<i32>() as f32 / all.len() as f32
}
/// How many of a hunter's packs were born with an answer to this.
fn answers(all: &[Trip], c: Class, g: Gift) -> f32 {
    let all: Vec<&Hunter> = of(all, c).flat_map(|t| &t.notes).filter(|n| n.hunt > 5).flat_map(|n| &n.pack).collect();
    all.iter().filter(|h| h.gift == Some(g) || h.second == Some(g)).count() as f32 / all.len() as f32
}
/// The one idea, for every hero: the wood answers how you fight, that is what makes the winter hard, and whoever always reaches for the same thing pays for it.
#[test]
fn the_wood_answers() {
    let human = many(96, Bot::Human, Rules::default(), HUNTS, None);
    let still = many(48, Bot::Human, Rules { still: true, ..Default::default() }, HUNTS, None);
    let open = many(144, Bot::Think, Rules { rash: true, ..Default::default() }, 12, None);
    let habit = many(144, Bot::Habit, Rules::default(), 12, None);
    for c in CLASSES {
        let won = |all: &[Trip]| 100 * of(all, c).filter(|t| t.won).count() / of(all, c).count();
        let own = Known::plain(c.kit()[0]).way().gift();
        let theirs = answers(&habit, c, own);
        let others = CLASSES.into_iter().filter(|&o| o != c).map(|o| answers(&habit, o, own)).sum::<f32>() / 2.;
        println!("{c:?} wins {}%, {}% when children learn nothing. A habit costs {:.1} HP a hunt, an open mind {:.1}. {:.0}% have the answer, {:.0}% for the others",
            won(&human), won(&still), blood(&habit, c), blood(&open, c), theirs * 100., others * 100.);
        assert!((30..=75).contains(&won(&human)) && won(&still) >= won(&human) + 15, "{c:?}");
        assert!(theirs > 0.25 && theirs > 1.5 * others, "{c:?}: the pack shows who bred it");
    }
    // One hero alone is too few to tell. `--example meter` measures each.
    let price = CLASSES.map(|c| blood(&habit, c) / blood(&open, c)).iter().sum::<f32>() / 3.;
    assert!(price > 1.15, "a habit has to cost something: {price:.2}");
    let first: Vec<_> = human.iter().flat_map(|t| &t.notes).filter(|n| n.hunt == 5).collect();
    assert!(first.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() * 4 <= first.len(), "the first Elder");
    // The owner's own example: an archer who keeps away from the fast ones soon has a fast pack.
    let shy = many(18, Bot::Shy, Rules::default(), 10, Some(Class::Lal));
    let swift = |all: &[Trip]| {
        let all: Vec<_> = of(all, Class::Lal).flat_map(|t| &t.notes).filter(|n| (6..=10).contains(&n.hunt)).flat_map(|n| &n.pack).collect();
        100 * all.iter().filter(|h| fast(h)).count() / all.len()
    };
    println!("fast ones: {}% for the archer who avoids them, {}% for one who takes what works", swift(&shy), swift(&open));
    assert!(swift(&shy) >= 50 && swift(&shy) > swift(&open) + 10);
}
/// No short way through the winter.
#[test]
fn no_short_cuts() {
    let careful = rate(&many(30, Bot::Think, Rules::default(), HUNTS, None));
    let rush = rate(&many(12, Bot::Rush, Rules::default(), HUNTS, None));
    println!("careful {careful}%  never attacks {rush}%");
    assert!(careful >= 75 && rush <= 10);
}
