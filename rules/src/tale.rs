use crate::*;
use serde::{Deserialize, Serialize};

/// Something beside the road. It takes a night and can end in two ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tale {
    Well,
    Snare,
    Truce,
    Cloak,
    Mirror,
    Root,
}
pub const TALES: [Tale; 6] = [Tale::Well, Tale::Snare, Tale::Truce, Tale::Cloak, Tale::Mirror, Tale::Root];

impl Tale {
    pub fn name(self) -> &'static str {
        ["The Moon Well", "The Snare", "The Truce", "The Empty Cloak", "The Other Moon", "The Root Tunnel"][self as usize]
    }
    pub fn text(self) -> &'static str {
        [
            "The water glows, and somebody is humming below it.",
            "A young hunter hangs in a rope. It stopped struggling a while ago.",
            "Two beasts lie down on either side of a flat stone. They wait for a third.",
            "It still stands the way its owner stood.",
            "The moon in the pool is younger than the one above it.",
            "Warm air comes out of it, and it is just wide enough.",
        ][self as usize]
    }
    /// What each way out is called and what it does.
    pub fn ways(self) -> [(&'static str, &'static str); 2] {
        match self {
            Tale::Well => [("Drink", "Heal to full."), ("Listen", "Gain 6 XP.")],
            Tale::Snare => [("Cut it down", "It walks with you now, and nobody else."), ("Watch it closely", "Learn its skill.")],
            Tale::Truce => [("Sit with them", "The strongest hunter leaves the pack."), ("Send your beast", "It gains a second gift.")],
            Tale::Cloak => [("Take the sword", "+2 damage. Lose 8 max HP."), ("Take the cloak", "+8 max HP.")],
            Tale::Mirror => [("Step in", "You get 3 nights back."), ("Break the water", "One of your skills gains a gift.")],
            Tale::Root => [("Crawl through", "3 more nights pass. Gain 9 XP."), ("Sleep inside", "Heal half your HP. Your beast recovers.")],
        }
    }
    /// Whether this tale has something to offer now: at least one way out must be open.
    pub fn fits(self, run: &Run) -> bool {
        match self {
            Tale::Truce => run.pack.len() > 2 && self.open(run, 1),
            _ => self.open(run, 0) || self.open(run, 1),
        }
    }
    pub fn open(self, run: &Run, i: usize) -> bool {
        i < 2 && self.shut(run, i).is_none()
    }
    /// Why way `i` can't be taken.
    pub fn shut(self, run: &Run, i: usize) -> Option<&'static str> {
        let near = |nights: i32| (run.eve() - 1 - run.night < nights).then_some("The Elder is too close for that.");
        match (self, i) {
            (Tale::Snare, 1) if run.hero.learned.len() >= run.hero.slots() => Some("You have no room for a skill."),
            (Tale::Root, 0) => near(3),
            (Tale::Truce, 1) if run.beast.is_none() => Some("Nobody walks with you."),
            (Tale::Truce, 1) if run.beast.as_ref().is_some_and(|b| b.0.second.is_some()) => Some("It wears two gifts already."),
            (Tale::Mirror, 0) if run.night <= REGION * run.elders + 1 => Some("The nights here are still young."),
            (Tale::Mirror, 1) if run.hero.learned.iter().all(|k| k.gifts() > 1) => Some("You have no skill for it."),
            _ => None,
        }
    }
    pub(crate) fn end(self, run: &mut Run, i: usize) {
        let max = |run: &mut Run, n: i32| {
            run.hero.max_hp += n;
            run.hero.hp = (run.hero.hp + n.max(0)).min(run.hero.max_hp);
        };
        match (self, i) {
            (Tale::Well, 0) => run.hero.hp = run.hero.max_hp,
            (Tale::Well, _) => run.hero.xp += 6,
            (Tale::Snare, 0) => {
                let cub = run.cub();
                run.root(vec![cub.blood()]);
                let (id, p) = (cub.id, run.here());
                run.note(id, Deed::Snare(p));
                run.warm(id, 2);
                // Whoever walked with you so far goes home.
                if let Some((old, _)) = run.beast.replace((Hunter { known: true, ..cub }, false)) {
                    run.note(old.id, Deed::Passed(id));
                    run.house(old);
                }
            }
            (Tale::Snare, _) => {
                let cub = run.cub();
                let k = Known { skill: cub.body.skill(), rank: 1, gift: cub.gift, second: cub.second, lent: None, reach: 0 };
                match run.hero.learned.iter_mut().find(|o| o.skill == k.skill) {
                    // You know it already: only a gift you lack is worth having.
                    Some(o) if o.gift.is_none() => *o = k,
                    Some(o) if o.second.is_none() && o.gift != k.gift => o.second = k.gift,
                    Some(_) => return run.hero.xp += 6,
                    None => run.hero.learned.push(k),
                }
                run.news.push(News::Learned(k));
                run.note(cub.id, Deed::Watched(k.skill));
            }
            (Tale::Truce, 0) => {
                if let Some(i) = (0..run.pack.len()).max_by_key(|&i| (run.pack[i].level, run.pack[i].max_hp())) {
                    run.pack.remove(i);
                }
            }
            (Tale::Truce, _) => {
                if let Some((b, _)) = &mut run.beast {
                    let free: Vec<_> = GIFTS.into_iter().filter(|&g| g != b.body.gift() && !b.has(g)).collect();
                    let g = free[run.rng.pick(free.len())];
                    if b.gift.is_none() { b.gift = Some(g) } else { b.second = Some(g) }
                    let id = b.id;
                    run.note(id, Deed::Gifted(g));
                }
            }
            (Tale::Cloak, 0) => {
                run.hero.might += 2;
                max(run, -8);
            }
            (Tale::Cloak, _) => max(run, 8),
            (Tale::Mirror, 0) => run.night = (run.night - 3).max(REGION * run.elders + 1),
            (Tale::Mirror, _) => {
                let pick = run.rng.pick(GIFTS.len());
                if let Some(k) = run.hero.learned.iter_mut().find(|k| k.gifts() < 2) {
                    let g = (0..GIFTS.len()).map(|i| GIFTS[(pick + i) % GIFTS.len()]).find(|&g| !k.has(g));
                    if k.gift.is_none() { k.gift = g } else { k.second = g }
                    let k = *k;
                    run.news.push(News::Learned(k));
                }
            }
            (Tale::Root, 0) => {
                run.pass(3);
                run.hero.xp += 9;
            }
            (Tale::Root, _) => {
                run.hero.hp = (run.hero.hp + run.hero.max_hp / 2).min(run.hero.max_hp);
                run.beast.iter_mut().chain(&mut run.other).for_each(|b| b.1 = false);
            }
        }
    }
}
