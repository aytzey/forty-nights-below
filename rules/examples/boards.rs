use nights_rules::*;
/// Counts boards that are empty, walled off by hares, or idle on turn one.
fn main() {
    let goals = [Goal::Seed, Goal::Lanterns, Goal::Fire, Goal::Stones, Goal::Flight, Goal::Cage, Goal::Alpha, Goal::Elder, Goal::Hart];
    let (mut empty, mut n, mut cut, mut pinned) = (0, 0, 0, 0);
    for seed in 0..400u64 { for g in goals { for region in 0..4 {
        let mut d = Dice(seed * 977 + region as u64);
        let b = Board::make(g, [9; 2], region, &mut d);
        n += 1;
        empty += b.tiles.iter().all(|t| *t == Tile::Ground) as i32;
        let mut next = 0;
        let pack = (0..5).map(|i| wild(4, &mut next, &mut d, &[BODIES[i]])).collect();
        let f = Fight::new(Hero::new(Class::Lal), 5, b, Cast { pack, ready: true, ..Default::default() }, &mut d);
        let map = f.board.flood(f.at, false, |h| f.hares.contains(&h), |_| false);
        cut += f.board.sites.iter().chain([&f.board.gate]).any(|&h| map.steps(h).is_none()) as i32;
        pinned += (f.forecast().loss > 0) as i32;
    } } }
    println!("{n} boards, {empty} empty, {cut} with a goal walled off by hares, {pinned} where standing still hurts on turn one");
}
