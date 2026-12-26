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

fn rate(all: &[Trip]) -> usize {
    100 * all.iter().filter(|t| t.won).count() / all.len()
}
/// The one idea: the wood answers how you fight, and that is what makes the winter hard.
#[test]
fn the_wood_answers() {
    let human = many(150, Bot::Human, Rules::default(), HUNTS, None);
    let still = many(75, Bot::Human, Rules { still: true, ..Default::default() }, HUNTS, None);
    println!("human {}%  without children that learn {}%", rate(&human), rate(&still));
    assert!((40..=75).contains(&rate(&human)));
    assert!(rate(&still) >= rate(&human) + 20);
    for c in CLASSES {
        let of: Vec<_> = human.iter().filter(|t| t.run.hero.class == c).collect();
        let won = 100 * of.iter().filter(|t| t.won).count() / of.len();
        println!("{c:?} {won}%");
        assert!((30..=80).contains(&won), "{c:?}");
    }
    let first: Vec<_> = human.iter().flat_map(|t| &t.notes).filter(|n| n.hunt == 5).collect();
    assert!(first.iter().filter(|n| n.outcome == Some(Outcome::Dead)).count() * 4 <= first.len() + 8, "the first Elder");
    // The owner's own example: an archer who keeps away from the fast ones soon has a fast pack.
    let fast_ones = |b: Bot| {
        let trips = many(24, b, Rules::default(), 10, Some(Class::Lal));
        let all: Vec<_> = trips.iter().flat_map(|t| &t.notes).filter(|n| n.hunt > 5).flat_map(|n| n.pack.clone()).collect();
        100 * all.iter().filter(|h| fast(h)).count() / all.len()
    };
    let (shy, other) = (fast_ones(Bot::Shy), fast_ones(Bot::Human));
    println!("fast ones: {shy}% for the archer who avoids them, {other}% for anybody else");
    assert!(shy >= 50 && shy > other + 15);
}
/// The answer to a way you like is much more common than it is for somebody else.
#[test]
fn a_habit_is_answered() {
    let likes: Vec<(Way, Vec<Trip>)> = [Way::Shot, Way::Strike, Way::Fire].into_iter().map(|w| (w, many(12, Bot::Likes(w), Rules::default(), 10, master(w)))).collect();
    let share = |t: &[Trip], g: Gift| {
        let all: Vec<&Hunter> = t.iter().flat_map(|t| &t.notes).filter(|n| n.hunt > 5).flat_map(|n| &n.pack).collect();
        all.iter().filter(|h| h.gift == Some(g)).count() as f32 / all.len() as f32
    };
    for (w, t) in &likes {
        let own = share(t, w.gift());
        let others = likes.iter().filter(|o| o.0 != *w).map(|o| share(&o.1, w.gift())).sum::<f32>() / 2.;
        println!("{w:?}: {:.0}% have the answer, {:.0}% for the others", own * 100., others * 100.);
        assert!(own > 1.5 * others, "{w:?}");
    }
}
/// No short way through the winter.
#[test]
fn no_short_cuts() {
    let careful = rate(&many(72, Bot::Think, Rules::default(), HUNTS, None));
    let rush = rate(&many(24, Bot::Rush, Rules::default(), HUNTS, None));
    println!("careful {careful}%  never attacks {rush}%");
    assert!(careful >= 75 && rush <= 10);
}
