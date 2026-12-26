//! Plays whole winters. Every bot looks one turn ahead and wants something else.
use nights_rules::*;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bot {
    /// Takes whatever works best tonight.
    Think,
    /// Likes one way of killing more than all the others.
    Likes(Way),
    /// Keeps away from everything fast and kills the slow ones: the archer of the very first idea.
    Shy,
    /// Never attacks, only does what it came for.
    Rush,
    /// Wants what Think wants, but misjudges, thinks two steps ahead and takes the first good thing.
    Human,
    /// Fights like Think but never looks at the marked hexes.
    Blind,
    /// Fights like Think, but never notices what a child has learned.
    Naive,
    /// Likes one way for five hunts, then the one that hurts its answer, and on around the wheel.
    Turns(Way),
    /// Never leaves the hex it starts on.
    Rooted,
    /// Every hero with its own habit: always the way of its first attack.
    Habit,
    /// The same habit for five hunts, then on around the wheel.
    Turner,
}
impl Bot {
    /// What it is after in this hunt.
    fn tonight(self, hunt: i32, class: Class) -> Bot {
        let own = Known::plain(class.kit()[0]).way();
        match self {
            Bot::Habit => Bot::Likes(own),
            Bot::Turner => Bot::Turns(own).tonight(hunt, class),
            Bot::Turns(w) => Bot::Likes((1..(hunt + 4) / 5).fold(w, |w, _| w.gift().weak().unwrap_or(Way::Slam))),
            b => b,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Rules {
    /// Children are born without any answer, survivors stay as they are.
    pub still: bool,
    /// Whoever would think at home takes what comes instead.
    pub rash: bool,
    /// Something you have from the first hunt on.
    pub extra: Option<Extra>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    Boon(Boon),
    Skill(Skill),
    Relic(Relic),
    Item(Item),
    /// One more of it every hunt.
    Tool(Tool),
}
/// What one hunt was like.
#[derive(Clone, Debug, Default)]
pub struct Note {
    pub hunt: i32,
    pub goal: Option<Goal>,
    pub scene: Option<Scene>,
    pub outcome: Option<Outcome>,
    pub turns: i32,
    pub hp: (i32, i32),
    pub foes: usize,
    pub kills: Vec<(Way, Body, Option<Gift>)>,
    /// Most kills in one turn, the night after it counted in.
    pub burst: usize,
    /// Gifts and bodies of whoever came.
    pub pack: Vec<Hunter>,
    /// Turns in which a swift or slow one marked you: (turn, swift marks, swift ones, slow marks, slow ones).
    pub threat: Vec<(i32, i32, i32, i32, i32)>,
    pub lost: i32,
    /// Turns with two plans about equally good that kill somebody else or leave you with something else.
    pub ties: i32,
    /// Turns in which nobody died, and in which nobody even lost HP.
    pub quiet: i32,
    pub idle: i32,
    /// Beasts thrown against a wall, against each other, into water, into a pit; thorns and fire that hurt one.
    pub ground: [i32; 6],
    /// How often each skill was used, in the order of the enum, and how many hunts it was at hand.
    pub used: [i32; 12],
    pub known: [bool; 12],
    pub tools: Vec<Tool>,
    /// HP the pack lost to: your attack, your other skills, tools, your beast, each other, what lay on the ground, poison.
    pub harm: [i32; 7],
    /// HP you lost, and to what.
    pub toll: Vec<(String, i32)>,
}
pub struct Trip {
    pub won: bool,
    pub run: Run,
    pub notes: Vec<Note>,
}

pub fn fast(h: &Hunter) -> bool {
    h.has(Gift::Swift)
}
/// Whoever has this way in hand from the start.
pub fn master(w: Way) -> Option<Class> {
    match w { Way::Shot => Some(Class::Lal), Way::Strike => Some(Class::Boran), Way::Fire => Some(Class::Saye), _ => None }
}
fn worth(f: &Fight, bot: Bot, from: usize) -> f32 {
    let fc = f.night_of(false);
    let a = if bot == Bot::Blind && f.over.is_none() { f } else { &fc.after };
    let mut s = a.hero.hp as f32 * 4. - a.poison as f32 * 3.;
    match a.over {
        Some(Outcome::Dead) => return -5000.,
        Some(Outcome::Goal) => s += 150.,
        None => {}
    }
    for (h, w) in &a.dead[from.min(a.dead.len())..] {
        s += match bot {
            Bot::Likes(l) if l == *w => 45.,
            Bot::Likes(_) => 6.,
            Bot::Shy if fast(h) => 0.,
            _ => 22.,
        }
    }
    for u in a.units.iter().filter(|u| u.foe()) {
        // Whoever has to fall before you may go home is nobody to avoid.
        let shuns = bot == Bot::Shy && fast(&u.hunter) && !(u.crowned && !f.leaves());
        s -= if bot == Bot::Rush || shuns { 0. } else { 8. + 3. * u.hp as f32 - 3. * u.dazed as i32 as f32 - 2. * u.poison.min(u.hp) as f32 };
        let d = u.at.dist(a.at) as f32;
        s += match bot {
            Bot::Shy => (if shuns { 1.6 } else { 0.4 }) * d.min(6.),
            Bot::Rush => 0.5 * d.min(4.),
            _ if a.hero.class == Class::Lal => 0.4 * d.min(4.),
            _ => -0.3 * d,
        };
    }
    s += a.units.iter().filter(|u| u.friend).map(|u| 4. + 2. * u.hp as f32).sum::<f32>();
    if let Some(t) = a.next_site() && a.over.is_none() {
        let d = a.board.flood(t, false, |_| false).steps(a.at).unwrap_or(20) as f32;
        let left = match a.board.goal {
            Goal::Lanterns | Goal::Stones => 14. * a.lit.iter().filter(|l| !**l).count() as f32,
            Goal::Cage => 14.,
            _ => 0.,
        };
        s -= left + d * if bot == Bot::Rush { 4. } else { 0.8 + 0.25 * a.turn as f32 };
    }
    s - a.drain as f32 * 2.
}
pub fn moves(f: &Fight, bot: Bot) -> Vec<Act> {
    let mut v: Vec<Act> = if bot == Bot::Rooted { vec![] } else { f.reach().into_iter().map(|(h, _)| Act::Walk(h)).collect() };
    for i in 0..f.skills().len() {
        let moves = matches!(f.skills()[i].skill, Skill::Tumble | Skill::Switch | Skill::Pounce | Skill::Charge);
        if f.ready(i) && (bot != Bot::Rush || f.skills()[i].damage() == 0) && !(moves && bot == Bot::Rooted) {
            v.extend(f.targets(i).into_iter().map(|h| Act::Use(i, h)));
        }
    }
    for i in 0..f.hero.tools.len() {
        let t = f.hero.tools[i];
        if t == Tool::Cake && f.hero.hp > f.hero.max_hp - 5 { continue }
        v.extend(f.throws(i).into_iter().map(|h| Act::Tool(i, h)));
    }
    for u in f.units.iter().filter(|u| u.friend && !u.sent) {
        v.extend(f.sends(u.id()).into_iter().map(|h| Act::Send(u.id(), h)));
    }
    v
}
/// Somebody with a habit reaches for the same way first and leaves the others for when nothing else is left.
fn habit(f: &Fight, a: Act, bot: Bot) -> f32 {
    let Bot::Likes(l) = bot else { return 0. };
    let own = match a {
        Act::Use(i, _) => match f.skills()[i] {
            k if matches!(k.skill, Skill::Heave | Skill::Switch) => l == Way::Slam,
            k if k.damage() == 0 => return 0.,
            k => k.way() == l || k.has(l.gift()) || l == Way::Slam && k.push() > 0,
        },
        Act::Send(..) => l == Way::Kin,
        _ => return 0.,
    };
    if own { 10. } else { -20. }
}
/// The best way to spend a turn, and how many plans with another outcome were about as good.
fn plan(f: &Fight, bot: Bot, width: usize) -> (Vec<Act>, i32) {
    let from = f.dead.len();
    let mut plain = f.clone();
    if bot == Bot::Naive { plain.units.iter_mut().filter(|u| u.foe()).for_each(|u| (u.hunter.gift, u.hunter.second) = (None, None)) }
    let f = &plain;
    let width = if bot == Bot::Human { 2 } else { width };
    let mut dice = Dice(f.at.idx() as u64 * 977 + f.turn as u64 * 31 + f.hero.hp as u64 * 7 + f.units.len() as u64);
    let mut best = (worth(f, bot, from), vec![], f.clone());
    let mut row = vec![best.clone()];
    // What comes of a plan: who is dead, and whether you did what you came for.
    let sign = |g: &Fight| { let mut d: Vec<u32> = g.dead[from..].iter().map(|d| d.0.id).collect(); d.sort(); (d, g.quest as u8, g.lit.clone()) };
    let mut ends = vec![(best.0, sign(f))];
    for _ in 0..7 {
        let mut next: Vec<(f32, Vec<Act>, Fight)> = vec![];
        for (_, acts, g) in &row {
            for a in moves(g, bot) {
                // Two walks in a row are one walk.
                if matches!((acts.last(), a), (Some(Act::Walk(_)), Act::Walk(_))) { continue }
                let Some(h) = g.after(a) else { continue };
                let tool = matches!(a, Act::Tool(..)) as i32 as f32 * 9.;
                let v = worth(&h, bot, from) + habit(g, a, bot) - tool + if bot == Bot::Human { dice.pick(28) as f32 - 14. } else { 0. };
                let mut p = acts.clone();
                p.push(a);
                next.push((v, p, h));
            }
        }
        next.sort_by(|a, b| b.0.total_cmp(&a.0));
        next.dedup_by(|a, b| a.0 == b.0 && a.2.at == b.2.at && a.2.ap == b.2.ap);
        next.truncate(width);
        ends.extend(next.iter().map(|n| (n.0, sign(&n.2.night_of(false).after))));
        let Some(top) = next.first() else { break };
        // A misjudged step still counts: the second look is as unsure as the first.
        if top.0 > best.0 { best = top.clone() }
        row = next;
        if row.iter().all(|r| r.2.over.is_some()) { break }
    }
    ends.retain(|k| k.0 > best.0 - 6.);
    ends.sort_by(|a, b| a.1.cmp(&b.1));
    ends.dedup_by(|a, b| a.1 == b.1);
    (best.1, ends.len() as i32)
}
/// Plans that are about as good as the best one (4 HP) and end differently: somebody else dies, or something else gets done.
pub fn choices(f: &Fight) -> usize {
    let from = f.dead.len();
    let mut ends: Vec<(f32, Vec<u32>, i32)> = moves(f, Bot::Think).into_iter().filter_map(|a| {
        let g = f.after(a)?;
        let (acts, _) = plan(&g, Bot::Think, 3);
        let g = acts.into_iter().try_fold(g, |g, a| g.after(a))?.night_of(false).after;
        let mut dead: Vec<u32> = g.dead[from..].iter().map(|d| d.0.id).collect();
        dead.sort();
        Some((worth(&g, Bot::Blind, from), dead, g.lit.iter().filter(|l| **l).count() as i32 + g.opened as i32))
    }).collect();
    let best = ends.iter().map(|e| e.0).fold(f32::MIN, f32::max);
    ends.retain(|e| e.0 >= best - 16.);
    ends.sort_by(|a, b| (&a.1, a.2).cmp(&(&b.1, b.2)));
    ends.dedup_by(|a, b| (&a.1, a.2) == (&b.1, b.2));
    ends.len()
}
fn hurt(ev: &[Event]) -> i32 {
    ev.iter().map(|e| if let Event::Hurt(Who::Unit(_), n) = e { *n } else { 0 }).sum()
}
pub fn hunt(run: &mut Run, bot: Bot, see: &mut dyn FnMut(&Run)) -> Note {
    let bot = bot.tonight(run.hunt, run.hero.class);
    let f = run.fight().unwrap();
    let mut n = Note { hunt: run.hunt, goal: Some(f.board.goal), scene: f.play.as_ref().map(|p| p.scene), foes: run.wood.len(), pack: run.wood.clone(), hp: (f.hero.hp, 0), ..Default::default() };
    for _ in 0..30 {
        see(run);
        let f = run.fight().unwrap().clone();
        if f.over.is_some() { break }
        let marks: Vec<(bool, bool)> = f.units.iter().filter(|u| u.foe()).map(|u| (fast(&u.hunter), f.marks(u).contains(&f.at))).collect();
        let c = |s: bool, m: bool| marks.iter().filter(|k| k.0 == s && (!m || k.1)).count() as i32;
        n.threat.push((f.turn, c(true, true), c(true, false), c(false, true), c(false, false)));
        let (acts, ties) = plan(&f, bot, 6);
        n.ties += (ties > 1) as i32;
        let (hp, max) = (f.hero.hp, f.hero.max_hp);
        let before = f.dead.len();
        let mut all: Vec<Event> = vec![];
        for a in acts {
            let f = run.fight().unwrap();
            if f.over.is_some() { break }
            match a {
                Act::Use(i, _) => n.used[f.skills()[i].skill as usize] += 1,
                Act::Tool(i, _) => n.tools.push(f.hero.tools[i]),
                _ => {}
            }
            // Only the naive one tries what can't be done.
            let Ok(ev) = run.act(a) else { assert!(bot == Bot::Naive); break };
            n.harm[match a { Act::Use(0, _) => 0, Act::Use(..) => 1, _ => 2 }] += hurt(&ev);
            all.extend(ev);
        }
        let g = run.fight().unwrap().clone();
        if g.over.is_none() {
            let out = g.night_of(false);
            let dies = out.after.over == Some(Outcome::Dead);
            // Home, when the work is done and it would only cost blood.
            let done = g.leaves() && (bot == Bot::Rush || out.loss > 2 || g.hero.hp * 5 < max * 2 || g.turn >= g.night || bot == Bot::Shy && g.units.iter().filter(|u| u.foe()).all(|u| fast(&u.hunter)));
            if done || g.leaves() && (dies || g.hero.hp * 4 < max && out.loss > 0) && bot != Bot::Blind {
                run.act(Act::Leave).unwrap();
            } else {
                let ev = run.act(Act::End).unwrap();
                let (mut by, mut from) = (5, 0);
                for (i, e) in ev.iter().enumerate() {
                    let new = match e {
                        Event::Strike(Who::Unit(id), ..) | Event::Cast(Who::Unit(id), ..) | Event::Leap(Who::Unit(id), ..) => if g.unit(*id).is_some_and(|u| u.friend) { 3 } else { 4 },
                        Event::Poison(_) => 6,
                        Event::Burst(_) | Event::Gust(_) | Event::Herd(..) | Event::Roar(_) => 5,
                        _ => continue,
                    };
                    n.harm[by] += hurt(&ev[from..i]);
                    (by, from) = (new, i);
                }
                n.harm[by] += hurt(&ev[from..]);
                all.extend(ev);
            }
        }
        let g = run.fight().unwrap();
        n.quiet += (g.dead.len() == before) as i32;
        n.idle += !all.iter().any(|e| matches!(e, Event::Hurt(Who::Unit(_), _) | Event::Die(..))) as i32;
        let mut to = String::from("your own step");
        for e in &all {
            match e {
                Event::Strike(Who::Unit(id), ..) | Event::Cast(Who::Unit(id), ..) | Event::Great(id, _) => if let Some(u) = f.unit(*id).or(g.unit(*id)) { to = format!("{:?} {}", u.hunter.body, if u.crowned { "crowned" } else { "" }) },
                Event::Poison(_) => to = "poison".into(),
                Event::Pop(_) => to = "a burst".into(),
                Event::Dark(_) => to = "the dark".into(),
                Event::Burst(_) | Event::Gust(_) | Event::Herd(..) | Event::Roar(_) => to = "the scene".into(),
                Event::Turn(_) => to = "your own step".into(),
                Event::Hurt(Who::Hero, n0) => n.toll.push((to.clone(), *n0)),
                _ => {}
            }
        }
        for (i, e) in all.iter().enumerate() {
            let at = match e {
                Event::Shove(Who::Unit(_), _, _, Crash::Solid) => 0,
                Event::Shove(Who::Unit(_), _, _, Crash::Body) => 1,
                Event::Shove(Who::Unit(_), _, _, Crash::Water) => 2,
                Event::Shove(Who::Unit(_), _, _, Crash::Pit) => 3,
                Event::Die(_, Way::Fire, _) => 5,
                Event::Shove(Who::Unit(_), _, h, _) if g.board.tile(*h) == Tile::Thorn && matches!(all.get(i + 1), Some(Event::Hurt(..))) => 4,
                _ => continue,
            };
            n.ground[at] += 1;
        }
        n.burst = n.burst.max(g.dead.len() - before);
        n.lost += (hp - g.hero.hp).max(0);
        n.turns = g.turn;
    }
    let f = run.fight().unwrap();
    f.skills().iter().for_each(|k| n.known[k.skill as usize] = true);
    n.hp.1 = f.hero.hp;
    n.outcome = f.over;
    n.kills = f.dead.iter().map(|(h, w)| (*w, h.body, h.gift)).collect();
    n
}
/// How well this way would work on whoever is out there now: 0 when they all have the answer, 2 when it hurts them all double. The Elder to come counts for more.
fn works(run: &Run, w: Way) -> f32 {
    let heir = run.heir().into_iter().chain((run.hunt >= HUNTS).then(|| run.hart()));
    let all: Vec<(f32, f32)> = run.wood.iter().map(|h| (1., h.takes(w) as f32)).chain(heir.map(|h| (if run.until() == 0 { 8. } else { 1. }, h.takes(w) as f32))).collect();
    all.iter().map(|k| k.0 * k.1).sum::<f32>() / all.iter().map(|k| k.0).sum::<f32>()
}
/// What a trait is worth on your attack.
fn lends(run: &Run, g: Gift) -> f32 {
    match g {
        Gift::Ember => 4. * works(run, Way::Fire),
        Gift::Venom => 3. * works(run, Way::Venom),
        Gift::Tusks => 3. * works(run, Known::plain(run.hero.class.kit()[0]).way()),
        Gift::Swift => 5.,
        Gift::Shell => 2.,
        Gift::Wings => 2.,
    }
}
fn wants(run: &Run, i: Item) -> f32 {
    match i.slot {
        Slot::Hand => lends(run, i.gift),
        Slot::Coat => [6., 4., 2., 2., 2., 5.][i.gift as usize],
        Slot::Charm => lends(run, i.gift) * 0.6,
    }
}
fn picks(run: &Run, c: Card) -> f32 {
    match c {
        Card::Skill(s) if run.hero.learned.len() < KNOWS => 3. + 2. * works(run, Known::plain(s).way()) + s.damage() as f32,
        Card::Skill(_) => 0.,
        Card::Boon(b) => 4. + [0.5, 1., 1., 0.5, 1., 0.5, 1., 0.5, 2., 1.5, 1.5, 0.][b as usize],
    }
}
/// Everything before the next hunt. A `wise` one looks at who is out there and dresses for them, somebody with a habit for the habit, and the others take what comes.
fn home(run: &mut Run, dice: &mut Dice, wise: bool, bot: Bot) {
    let mut order: Vec<usize> = (0..run.camp.shelf.len()).collect();
    if !wise { dice.shuffle(&mut order) }
    order.sort_by_key(|&k| match run.camp.shelf[k] { Some(Good::Tool(Tool::Cake)) => 0, Some(Good::Item(i)) if run.hero.worn[i.slot as usize].is_none() => 1, Some(Good::Tool(_)) => 2, _ => 3 });
    for k in order {
        if matches!(run.camp.shelf[k], Some(Good::Item(_) | Good::Tool(_))) { run.buy(k); }
    }
    for s in SLOTS {
        let mut all: Vec<Item> = Item::all().filter(|&i| i.slot == s && (run.owns(i) || run.forges(i))).collect();
        dice.shuffle(&mut all);
        if let Bot::Likes(l) = bot { all.sort_by_key(|i| i.gift != l.gift()) } else if wise { all.sort_by(|&a, &b| wants(run, b).total_cmp(&wants(run, a))) } else if run.hero.worn[s as usize].is_some() { continue }
        if let Some(&i) = all.first() { if !run.dress(i) { run.forge(i); } }
    }
    for g in GIFTS { while run.camp.parts[g as usize] > PIECE { run.sell_part(g); } }
    if let Some((h, limps)) = run.beasts.first().cloned() {
        let best = run.camp.den.iter().filter(|o| limps || wise && lends(run, o.part()) > lends(run, h.part()) + 1.).max_by(|a, b| lends(run, a.part()).total_cmp(&lends(run, b.part()))).map(|o| o.id);
        if let Some(id) = best { run.take_along(id); }
    }
    let i = if wise { (0..run.roads.len()).max_by_key(|&i| match (run.roads[i].goal, &run.roads[i].prize) { (_, Some(Prize::Heart(_))) => 3, (Goal::Cage, _) => 2, (_, Some(Prize::Good(Good::Item(_)))) => 2, (Goal::Lanterns, _) => 0, _ => 1 }).unwrap() } else { dice.pick(run.roads.len()) };
    run.go(i);
}
pub fn winter(class: Class, seed: u64, bot: Bot, rules: Rules, until: i32) -> Trip {
    watched(class, seed, bot, rules, until, &mut |_| {})
}
/// The same, and `see` is shown every turn and every page.
pub fn watched(class: Class, seed: u64, bot: Bot, rules: Rules, until: i32, see: &mut dyn FnMut(&Run)) -> Trip {
    let mut run = Run::new(class, seed);
    let mut dice = Dice(seed ^ 0xb07);
    let mut notes = vec![];
    let wise = matches!(bot, Bot::Think | Bot::Shy) && !rules.rash;
    match rules.extra {
        Some(Extra::Boon(b)) => run.hero.take(Card::Boon(b), 0),
        Some(Extra::Skill(s)) => run.hero.take(Card::Skill(s), 0),
        Some(Extra::Relic(r)) => run.hero.wear(r),
        Some(Extra::Item(i)) => run.hero.worn[i.slot as usize] = Some(i),
        _ => {}
    }
    if let Stage::Fight(f) = &mut run.stage { f.hero = run.hero.clone(); f.ap = f.hero.ap; }
    loop {
        if run.fight().is_none() { see(&run) }
        match &run.stage {
            Stage::Fight(_) => {
                let n = hunt(&mut run, bot, see);
                notes.push(n);
                let before = run.wood.clone();
                run.leave();
                if rules.still && matches!(run.stage, Stage::Dusk(_)) {
                    for h in &mut run.wood {
                        (h.gift, h.second) = before.iter().find(|o| o.id == h.id).map_or((None, None), |o| (o.gift, o.second));
                        h.age = h.age.min(run.hunt / 4);
                    }
                    run.lessons = [0; 6];
                }
            }
            Stage::Dusk(_) | Stage::Page(_) => run.proceed(),
            Stage::Cards(c) => {
                let i = if wise { (0..c.len()).max_by(|&a, &b| picks(&run, c[a]).total_cmp(&picks(&run, c[b]))).unwrap() } else { dice.pick(c.len()) };
                run.choose_card(i, 0);
            }
            Stage::Relic(r) => {
                let i = dice.pick(r.len().max(1));
                run.choose_relic(i);
            }
            Stage::Home if run.hunt > until => return Trip { won: false, run, notes },
            Stage::Home => {
                if let Some(Extra::Tool(t)) = rules.extra { run.hero.tools.insert(0, t); }
                { let b = bot.tonight(run.hunt, run.hero.class); home(&mut run, &mut dice, wise, b) }
            }
            Stage::Mercy => run.judge(true),
            Stage::End(won) => return Trip { won: *won, run, notes },
        }
    }
}
/// Many winters at once, the three heroes in turn.
pub fn many(n: usize, bot: Bot, rules: Rules, until: i32, only: Option<Class>) -> Vec<Trip> {
    let jobs = Mutex::new(0..n);
    let out = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let Some(i) = jobs.lock().unwrap().next() else { return };
                // Another beast at the side of every hero each time.
                let t = winter(only.unwrap_or(CLASSES[i % 3]), 1000 + (i + i / 3) as u64, bot, rules, until);
                out.lock().unwrap().push((i, t));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|k| k.0);
    out.into_iter().map(|k| k.1).collect()
}
