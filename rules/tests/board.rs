//! The ground everybody stands on.
mod common;
use common::*;
use nights_rules::*;

/// No rock, water or thorns in the way: every goal can be walked to unhurt.
fn open(b: &Board, from: Hex, hare: Option<Hex>) -> bool {
    let map = b.flood(from, false, |h| b.tile(h) == Tile::Thorn || Some(h) == hare, |_| false);
    b.sites.iter().chain([&b.gate]).all(|&s| map.steps(s).is_some())
}
#[test]
fn hex_geometry_agrees_with_itself() {
    for a in Hex::all() {
        for d in 0..6 {
            let b = a.step(d);
            assert_eq!(a.dist(b), 1);
            assert_eq!(b.step((d + 3) % 6), a);
            assert_eq!(a.ray(b), Some(d));
            assert_eq!(a.toward(b), d, "a push straight on keeps its line");
        }
        for b in Hex::all().filter(|&b| b != a) {
            assert_eq!(b.step(a.toward(b)).dist(a), a.dist(b) + 1, "a push always leads away");
            let way = a.line(b);
            assert!(way.len() as i32 == a.dist(b) && way.last() == Some(&b) && a.dist(way[0]) == 1);
        }
    }
}
#[test]
fn boards_are_fair_and_different() {
    let mut rng = Dice(7);
    for goal in GOALS.into_iter().chain([Goal::Elder, Goal::Hart]) {
        for i in 0..600 {
            let region = i % 4;
            let b = Board::make(goal, [(i % 14) as u8; 2], region, &mut rng);
            assert!(open(&b, b.start, None), "{goal:?} {i}");
            assert!(b.tiles.contains(&Tile::Ice) == (region == 2) && (region != 3 || b.tiles.contains(&Tile::Pit)));
            assert_ne!(b.shape, (i % 14) as u8);
            assert!(b.tiles.iter().any(|&t| t != Tile::Ground));
        }
    }
}
#[test]
fn the_first_valley_has_nothing_but_stones() {
    for seed in 0..200 {
        let b = Board::first(&mut Dice(seed));
        assert!(b.goal == Goal::Alpha && b.tiles.iter().all(|t| matches!(t, Tile::Ground | Tile::Rock)) && open(&b, b.start, None));
    }
}
#[test]
fn a_hare_never_walls_off_a_goal() {
    let mut rng = Dice(3);
    for goal in GOALS.into_iter().chain([Goal::Elder, Goal::Hart]) {
        for i in 0..800 {
            let depth = 1 + i % 8;
            let pack = (0..room(depth) as u32).map(|k| hunter(k, BODIES[(k as usize + i as usize) % 6], 3)).collect();
            let board = Board::make(goal, [9; 2], region(depth), &mut rng);
            let mut f = Fight::new(Hero::new(Class::Boran), depth, board, Cast { pack, ready: true, ..Default::default() }, &mut rng);
            for _ in 0..4 {
                assert!(f.hares.len() == (goal != Goal::Hart) as usize || f.turn > 1, "{goal:?} {i}: nobody came out");
                for &h in &f.hares {
                    // Brambles hurt but don't stop you.
                    let map = f.board.flood(f.at, false, |o| o == h, |_| false);
                    assert!(f.board.sites.iter().chain([&f.board.gate]).all(|&s| map.steps(s).is_some()), "{goal:?} {i}: {h:?}");
                    assert!(h != f.board.gate && !f.board.sites.contains(&h));
                }
                holds(&f, "hares");
                if f.over.is_some() || f.act(Act::End).is_err() {
                    break;
                }
            }
        }
    }
}
