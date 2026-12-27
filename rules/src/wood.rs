//! The night in the wood: whoever lives grows, learns from what hurt it, and has young.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Birth {
    pub cub: Beast,
    pub mother: Beast,
    pub father: Option<Beast>,
}
/// What one night did.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Dusk {
    /// Whoever got away or was left in peace, before and after. Those who got away first.
    pub grown: Vec<(Beast, Beast)>,
    pub born: Vec<Birth>,
    /// Whoever came over the ridge because there was room.
    pub came: Vec<Beast>,
    /// What hurt them most since the last night, and what their young are born with for it.
    pub lesson: Option<Way>,
}
/// No body is more than this part of the wood.
const SHARE: usize = 3;

/// The wood of the first winter: three of each body, half of them grown, a third of them wild.
pub fn wood(next: &mut u32, rng: &mut Dice) -> Vec<Beast> {
    let mut all = vec![];
    for k in 0..FEEDS {
        *next += 1;
        let mut b = Beast { age: (k >= FEEDS / 2) as i32, ..Beast::new(*next, BODIES[k % 6]) };
        if rng.pick(3) == 0 { b.wild = Some(anything(rng)) }
        all.push(b);
    }
    all
}
fn anything(rng: &mut Dice) -> Wild {
    WILDS[rng.pick(WILDS.len())]
}
/// One night. `room` is how many the wood feeds next, `home` a whole night that makes everybody older.
/// `harm` is what your people did to all of them since the last one, by way.
pub fn night(herd: &mut Vec<Beast>, harm: [i32; 6], room: usize, home: bool, next: &mut u32, rng: &mut Dice) -> Dusk {
    let mut dusk = Dusk { lesson: WAYS.iter().copied().filter(|&w| harm[w as usize] > 0).max_by_key(|&w| (harm[w as usize], std::cmp::Reverse(w))), ..Default::default() };
    for b in herd.iter_mut() {
        let was = *b;
        let seen = b.today != Today::Unmet;
        b.age += (home || seen) as i32;
        if b.today == Today::Away {
            b.scar = b.sore().or(b.scar);
            // It has learnt what hurt it most. Whoever was born with the answer learns nothing new.
            if let Some(g) = b.sore().map(Way::answer).filter(|&g| g != b.body.gift()) { b.gift = Some(g) }
        }
        // The Elder learns without having been there.
        if b.elder && let Some(g) = dusk.lesson.map(Way::answer).filter(|&g| g != b.body.gift()) { b.gift = Some(g) }
        if seen { dusk.grown.push((was, *b)) }
        (b.today, b.hurt) = (Today::Unmet, [0; 6]);
    }
    dusk.grown.sort_by_key(|g| (g.0.today != Today::Away, std::cmp::Reverse(g.0.away), std::cmp::Reverse(g.0.age)));
    let away = |id: u32| dusk.grown.iter().any(|g| g.0.id == id && g.0.today == Today::Away);
    let share = |herd: &[Beast], b: Body| herd.iter().filter(|o| o.body == b).count() * SHARE >= room;
    // Mothers: whoever got away first, then the oldest. Two young each at most.
    let mut mothers: Vec<Beast> = herd.iter().filter(|b| b.age >= GROWN).copied().collect();
    mothers.sort_by_key(|b| (!away(b.id), !b.named(), std::cmp::Reverse(b.age), b.id));
    for m in mothers.iter().chain(&mothers) {
        // At home the last place is kept for a stranger.
        if herd.len() + home as usize >= room { break }
        let own = if away(m.id) { m.gift } else { None };
        let sought = own.or(dusk.lesson.map(Way::answer));
        // She looks for the one that has it, best of another kind.
        let bears = |b: &Beast| sought.is_some_and(|g| b.has(g));
        let father = herd.iter().filter(|b| b.id != m.id && b.age >= GROWN).max_by_key(|b| (bears(b), b.body != m.body, b.age, std::cmp::Reverse(b.id))).copied();
        let body = [Some(m.body), father.map(|f| f.body)].into_iter().flatten().find(|&b| !share(herd, b));
        let body = body.unwrap_or_else(|| BODIES.iter().copied().min_by_key(|&b| herd.iter().filter(|o| o.body == b).count()).unwrap());
        *next += 1;
        let mut cub = Beast { mother: Some(m.id), ..Beast::new(*next, body) };
        if bears(m) || father.as_ref().is_some_and(bears) { cub.gift = sought.filter(|&g| g != body.gift()) }
        let theirs: Vec<Wild> = [m.wild, father.and_then(|f| f.wild)].into_iter().flatten().filter(|&w| w != Wild::Golden).collect();
        if !theirs.is_empty() && rng.pick(2) == 0 {
            cub.wild = Some(theirs[rng.pick(theirs.len())]);
        } else if rng.pick(3) == 0 {
            cub.wild = Some(anything(rng));
        }
        herd.push(cub);
        dusk.born.push(Birth { cub, mother: *m, father });
    }
    while herd.len() < room {
        *next += 1;
        let few = BODIES.iter().copied().min_by_key(|&b| (herd.iter().filter(|o| o.body == b).count(), rng.pick(100))).unwrap();
        let mut b = Beast { age: rng.pick(2) as i32, ..Beast::new(*next, few) };
        if rng.pick(2) == 0 { b.wild = Some(anything(rng)) }
        herd.push(b);
        dusk.came.push(b);
    }
    dusk
}
/// Divides beasts into packs of these sizes. `first` lead them, in turn; their own blood comes with them, and one old one at most.
pub fn deal(herd: &[Beast], first: &[u32], sizes: &[usize], rng: &mut Dice) -> Vec<Vec<u32>> {
    let mut free: Vec<Beast> = herd.to_vec();
    rng.shuffle(&mut free);
    let mut packs = vec![];
    for (k, &n) in sizes.iter().enumerate() {
        if n == 0 || free.is_empty() { packs.push(vec![]); continue }
        let lead = first.get(k).and_then(|id| free.iter().position(|b| b.id == *id)).unwrap_or(0);
        let lead = free.remove(lead);
        let mut pack = vec![lead];
        while pack.len() < n && !free.is_empty() {
            let kin = |b: &Beast| b.mother == Some(lead.id) || lead.mother == Some(b.id) || b.mother.is_some() && b.mother == lead.mother;
            let old = pack.iter().any(|b: &Beast| b.stage() == 2);
            let best = (0..free.len()).max_by_key(|&i| {
                let b = &free[i];
                (!(old && b.stage() == 2), !first.contains(&b.id), kin(b), pack.iter().all(|o| o.body != b.body), std::cmp::Reverse(i))
            });
            pack.push(free.remove(best.unwrap()));
        }
        packs.push(pack.iter().map(|b| b.id).collect());
    }
    packs
}
