//! The book: everything there is to know, a chapter for each kind of thing. What it says comes from the rules, so that it stays true.
use crate::{battle::{BLOOD, YARN, example, half_heart, hud::{slot_at, tells}, soil}, card::{self, low, way_pic}, dress::{bust, part_pic}, field::wedge, game::*, icon, kit::*, paint::*};
use nights_rules::*;

pub const CHAPTERS: [&str; 12] = ["The lessons", "A round", "The signs", "The ground", "What is wrong", "The skills", "The beasts", "What they learn", "Twelve tricks", "Your people", "The parts", "The way down"];
/// The chapters another page leads to.
pub const LESSON: usize = 0;
pub const ROUND: usize = 1;
const SIGNS: usize = 2;
const GROUND: usize = 3;
const WRONG: usize = 4;
pub const SKILL: usize = 5;
const BEASTS: usize = 6;
const LEARN: usize = 7;
const TRICKS_: usize = 8;
const PEOPLE_: usize = 9;
pub const PART: usize = 10;
const WAY: usize = 11;

/// What stands at the front of a line.
enum Pic {
    Name(String),
    /// Wider or higher than a square: so many times as wide as high.
    Wide(&'static str, f32),
    Part(Part),
    Way(Way),
    Head(Box<Kind>),
    /// A thread of this colour.
    Thread(u32),
    Glyph(Icon),
    /// Half a heart.
    Half,
    Key(&'static str),
}
struct Row {
    pic: Pic,
    name: String,
    text: String,
    /// It has been done, or not yet.
    done: Option<bool>,
}
fn row(pic: Pic, name: impl Into<String>, text: impl Into<String>) -> Row {
    Row { pic, name: name.into(), text: text.into(), done: None }
}
fn icon(name: &str) -> Pic {
    Pic::Name(format!("icons/{name}"))
}
/// One page of a chapter.
struct Leaf {
    head: String,
    say: String,
    rows: Vec<Row>,
    /// The room over the lines for a drawing.
    room: f32,
}
fn leaf(head: impl Into<String>, say: impl Into<String>, rows: Vec<Row>) -> Leaf {
    Leaf { head: head.into(), say: say.into(), rows, room: 0. }
}
/// A whole sentence out of one that had no point.
fn point(v: &str) -> String {
    format!("{}.", v.trim_end_matches('.'))
}

/// Somebody of this class as they come.
fn someone(c: Class) -> Figure {
    let mut p = Person::new(FOLK, c as u8, c, 0, &mut Dice(1));
    (p.nature, p.flaw) = (Nature::Brave, Quirk::SweetTooth);
    Figure::of_person(&p, Hex(0, 0))
}
fn chapter(g: &Game, n: usize) -> Vec<Leaf> {
    match n {
        LESSON => vec![leaf("Seven small lessons", "Edda shows you one thing at a time, on a board of its own. A wrong move costs nothing there, and your expedition waits. All of them together take less than five minutes.", LESSONS.iter().map(|l| row(Pic::Name("folk/edda".into()), l.name(), l.text())).collect())],
        ROUND => round(),
        SIGNS => signs(),
        GROUND => {
            let of = |pic: Pic, t: Tile, burns: u8| { let (name, text) = soil(t, burns).unwrap(); row(pic, name, text) };
            vec![leaf("The ground", format!("Your own hits are small. The ground isn't: whatever a beast is pushed into costs it {SLAM} HP, and one of yours only {SCRAPE}."), vec![
                of(Pic::Wide("kit/hollow-bramble", 1.31), Tile::Thorn, 0),
                of(Pic::Wide("kit/hollow-rock", 1.11), Tile::Rock, 0),
                row(icon("domino"), "Somebody else", format!("A beast that is pushed into another one: both lose {SLAM} HP, and the other one is pushed on by 1. The border of the board is as hard as a rock.")),
                of(icon("undertow"), Tile::Water, 0),
                of(icon("pit"), Tile::Pit, 0),
                of(icon("frost"), Tile::Ice, 0),
                of(Pic::Wide("props/flame", 2.34), Tile::Ground, 2),
                row(icon("wings"), "Whoever flies", "Winged ones and Moths fly over all of it but rock. A push doesn't move them, unless they are asleep, pinned or in the water."),
            ])]
        }
        WRONG => wrong(),
        SKILL => CLASSES.iter().map(|&c| {
            let (u, (hp, lo, hi, steps, _)) = (someone(c), c.base());
            leaf(format!("The skills of the {}", c.name()), format!("{} {} has {hp} HP, walks {steps} hexes and hits for {lo} to {hi}. {} comes with everybody of the class, two others by luck, and one is learnt at the fire.", if c == Class::Archer { "An" } else { "A" }, c.name(), c.skills()[0].name()),
                c.skills().iter().map(|&s| row(Pic::Name(icon::skill(s)), s.name(), tells(&u, s, 0).replace('\n', " "))).collect())
        }).collect(),
        BEASTS => {
            let all = BODIES.iter().map(|&b| {
                let one = Beast { age: GROWN, ..Beast::new(1, b) };
                let u = Figure::of_beast(&one, Role::Plain, Hex(0, 0));
                row(Pic::Head(Box::new(Kind::Beast(one))), format!("{}: {} HP, {} to {} damage, {} steps", b.name(), u.max + EXTRA[0], u.lo, u.hi, u.steps), format!("{}.\n{}: {}.\n{}.", b.wants(), b.trick().name(), low(b.trick().text()), b.against()))
            }).collect();
            vec![leaf("The six beasts", format!("Each kind has its own rule for whom it wants, so you can decide whom it goes for. Young ones only bite. From their {} on they have a trick, which rests for 2 turns after that. After {OLD} nights they are old and never run. The numbers are those of a grown one on the first expedition.", if GROWN == 1 { "first night".into() } else { format!("night {GROWN}") }), all)]
        }
        LEARN => vec![
            leaf("What they learn", "A beast that gets away learns the answer to what hurt it most, and comes back with it. The Elder learns from what hurt the whole wood most. So change how you hunt, and let none of them go.", WAYS.iter().map(|&w| {
                let a = w.answer();
                row(Pic::Way(w), format!("{}: {}", w.name(), a.name()), format!("{}. Every {} is born with it.", a.text(), a.body().name()))
            }).collect()),
            leaf("Wild things", "They grow for no reason. Some beasts have one from birth, and others get one the moment half their HP is gone. No beast has two.", WILDS.iter().map(|&w| row(Pic::Name(icon::wild(w)), w.name(), point(w.text()))).collect()),
        ],
        TRICKS_ => vec![leaf("Twelve tricks", format!("Each of them turns the wood against itself. You have done {} of them so far.", ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "all twelve"][g.save.did.count_ones().min(12) as usize]),
            RUSES.iter().map(|&r| Row { done: Some(g.save.did >> r as u16 & 1 == 1), ..row(Pic::Name(icon::ruse(r)), r.name(), r.text()) }).collect())],
        PEOPLE_ => people(),
        PART => BODIES.chunks(2).map(|two| {
            // One kind on the left, the other on the right.
            let all = PLACES.iter().flat_map(|&q| two.iter().map(move |&b| Part(b, q))).map(|w| row(Pic::Part(w), w.name(), point(w.text()))).collect();
            leaf(format!("Parts of the {} and the {}", two[0].name(), two[1].name()), "A dead beast leaves parts, and one of yours can wear them for good: one each for head, eyes, back, arm, leg and tail. A new one takes the place of the old one.", all)
        }).collect(),
        _ => way(),
    }
}
fn round() -> Vec<Leaf> {
    let (_, lo, hi, ..) = Class::Archer.base();
    vec![
        leaf("A round", "First yours act, each of them once and in any order. Then every beast acts once. Then it begins again, until one side has nobody left.", vec![
            row(icon("focus"), "Pick", "Click one of yours, or their face at the bottom."),
            row(icon("stride"), "Walk", "They can go to every lit hex. Click one and they will act from there. Click it again and they only walk."),
            row(icon("shoot"), "Use a skill", "Click the skill, then whom it is for. If you choose none it is the first one. They come as close as they have to by themselves."),
            row(icon("watch"), "Look before you click", "With the mouse on a beast you see what the click would do: the damage, where everybody ends up, and which signs change."),
            row(icon("brace"), "Skills rest", "The first skill is always ready. The others have to rest, and the number on them says for how many turns."),
            row(icon("nature-stubborn"), "Done", "Whoever hasn't acted yet stays where they are, and the beasts have their turn."),
            row(icon("goad"), "Before the first round", "Drag yours to any lit hex. The threads show whom each beast will go for."),
            row(icon("runs"), "The end", "You have won when no beast is left. If those that are left only run you can let them. If all three of yours fall, the expedition is over."),
        ]),
        leaf("How hard a hit is", "Under your mouse stands what a hit will do, with everything in it. This is what it is made of.", vec![
            row(icon("hammer"), "Damage", format!("Between two numbers. For an Archer that is {lo} to {hi}.")),
            row(icon("mark"), "A critical hit", format!("Three times the damage to a beast, twice the damage to one of yours. By luck that is {}, and then it says lucky hit.", often(CRITICAL).replace("time in", "hit in"))),
            row(Pic::Name(icon::is("pinned")), "Critical for sure", "Every hit of yours on a beast that is pinned or in the water, and the first one on a beast that sleeps. A gold x3 stands beside its HP then."),
            row(icon("goad"), "Its own kind", "When a beast hits another beast, that is always critical: three times the damage."),
            row(icon("shell"), "Half", "A beast with the answer to your kind of damage takes half of it. One of yours takes half behind a Brace."),
            row(Pic::Way(Way::Arrow), "Kinds of damage", format!("There are {}: arrows, blows, pushes, fire, poison, and its own kind. The wood remembers which one hurt it.", ["none", "one", "two", "three", "four", "five", "six"][WAYS.len()])),
        ]),
        leaf("The keys", "Everything can be done with the mouse alone. If you like keys better:", vec![
            row(Pic::Key("1"), "1 to 4", "A skill. Once more: the next one it can be used on."),
            row(Pic::Key("Tab"), "Tab", "The next of yours. In this book, the next page."),
            row(Pic::Key("___"), "Space or Enter", "Does what is shown, or ends the round. While others act it hurries them."),
            row(Pic::Key("Esc"), "Escape or right click", "Takes back what you chose. If there is nothing to take back, Escape opens the menu."),
            row(Pic::Key("Shift"), "Shift, held", "Shows all signs, threads and numbers at full strength, and the card of whoever the mouse lies on."),
            row(Pic::Key("H"), "H", "This book, open at what the mouse lies on."),
            row(Pic::Key("F11"), "F11", "The whole screen, or a window."),
        ]),
    ]
}
fn signs() -> Vec<Leaf> {
    vec![
        Leaf { room: 150., ..leaf("The sign over a beast", "It says what this beast will do if nobody moves. As soon as you do something all the signs are worked out again, and the ones that change jump.", vec![
            row(icon("bites"), "A bite", "What every beast can do. A Moth and a Toad spit instead, up to 4 hexes far, and their picture is an arrow."),
            row(Pic::Name(icon::trick(Trick::Charge)), "The picture of its trick", "Each kind of grown beast has one. What it does stands in the chapter about the beasts."),
            row(icon("stride"), "It walks", "It reaches nobody, and only comes closer."),
            row(Pic::Name(icon::is("pinned")), "Pinned", "It can't walk, and from where it is it reaches nobody."),
            row(Pic::Name(icon::is("asleep")), "Asleep, or in the water", "It loses its turn."),
            row(icon("runs"), "It runs", "To the border on the far side. If the sign says Gone, it leaves at its next turn."),
            row(Pic::Half, "Half a heart", "By then half its HP is gone, and it will run or change."),
            row(Pic::Glyph(Icon::Skull), "A skull", "It falls before its turn comes."),
        ]) },
        leaf("Threads, numbers and hearts", "What the signs say is drawn on the board as well.", vec![
            row(Pic::Thread(YARN), "A thread to one of yours", "This is whom the beast will hit."),
            row(Pic::Thread(BONE), "A thin white thread", "This is whom it really wanted, but somebody stands in the way."),
            row(Pic::Thread(BLOOD), "A red thread", "It will hit one of its own kind, for three times the damage. The red number stands on whoever is hit."),
            row(Pic::Name("ui/heart-broken".into()), "A broken heart", "Whoever has it loses the last HP this round if you change nothing."),
            row(icon("pit"), "A pit beside the HP", "They will be thrown into it this round."),
            row(icon("mark"), "A gold x3", "Your next hit on this one is critical: three times the damage."),
            row(icon("scene-edge"), "The bar", "The number is what is left of the HP. The two small lines in the middle of a beast's bar mark half: there it runs or changes. What glimmers is what it would lose."),
            row(icon("fear"), "Ten small lights", "The fear of one of yours. When all ten are lit they break, or they rise above it."),
        ]),
    ]
}
fn wrong() -> Vec<Leaf> {
    // Somebody who has everything, on the board of the first lesson, tells it all in the words of the cards.
    let f = LESSONS[0].steps().remove(0).board.expect("the first lesson has a board");
    let of = |u: &Figure| card::state(&f, u).into_iter().map(|(pic, name, text)| row(Pic::Name(pic), name, if name == "Broken" { "One turn in 3 their nature does something else than you want.".into() } else { point(&text).replace(f.find(WREN).and_then(Figure::person).map_or("", |q| q.name()), "whoever roared") })).collect::<Vec<_>>();
    let mut beast = *f.units.iter().find(|u| !u.man()).unwrap();
    (beast.asleep, beast.wet, beast.pinned, beast.weak, beast.burning) = (true, true, true, true, true);
    (beast.poison, beast.hexed, beast.roar) = (VENOM, 2, Some(WREN));
    let mut man = someone(Class::Warden);
    man.risen = true;
    let mut yours = of(&man);
    (man.asleep, man.wet, man.pinned, man.watch, man.brace, man.broken) = (true, true, true, true, true, true);
    yours.splice(0..0, of(&man));
    vec![
        leaf("What can be wrong with a beast", "Small pictures beside the HP and on the body say so, and the card tells the rest. Asleep, pinned and in the water are the three to aim for.", of(&beast)),
        leaf("What can be wrong with yours", "Burning, poisoned and pinned are the same for yours, only fire hurts them less. The last three here are good for them.", yours),
    ]
}
fn people() -> Vec<Leaf> {
    let natures = NATURES.iter().map(|&n| row(Pic::Name(icon::nature(n)), n.name(), format!("{}.\nBroken: {}.", n.text(), low(n.broken())))).collect();
    let quirk = |q: Quirk| row(Pic::Name(icon::quirk(q)), q.name(), format!("{}.{}", q.text(), q.how().map_or(String::new(), |h| format!("\nEarned by {h}."))));
    vec![
        leaf("Natures", "Everybody has one, for life. What the first line says helps them every day. The second is what they do in one turn out of three once they have broken.", natures),
        leaf("Marks", "The first of these things that ever happens to somebody leaves its mark on them, and it stays. All of them are good to have.", QUIRKS.iter().copied().filter(|q| q.mark()).map(quirk).collect()),
        leaf("Flaws", "Everybody is born with one of these.", QUIRKS.iter().copied().filter(|q| !q.mark()).map(quirk).collect()),
        leaf("Fear, the Edge and wounds", "Your people can take more than their HP says. But not for ever.", vec![
            row(icon("fear"), "Fear", format!("It comes from critical hits, from Moths, from beasts that change, and most of all from seeing a friend fall to 0 HP: {DREAD}. A kill or a critical hit of their own takes some away.")),
            row(icon("nature-coward"), "Broken", format!("At {TERROR} fear they break. One turn in three their nature does something else than you want, until you reach the fire. At {TERROR} again they fall to 0 HP.")),
            row(icon("nature-brave"), "Risen", format!("Or they rise above it, {}: no more fear in this fight, 2 more damage, and some HP back.", often(RISES))),
            row(Pic::Name("ui/heart-broken".into()), "The Edge", format!("That is 0 HP. They still stand and act. But from then on every hit brings them down {}. Whoever is healed is off the Edge.", often(DEATH))),
            row(icon("feint"), "Down", format!("If the others win the fight they get up again, with {}% of their HP and a wound: 4 HP less until they stay at home for one expedition.", 100 / RISE)),
            row(Pic::Wide("props/grave", 1.43), "Dead", "If all three fall the last one of them stays in the wood for good. The other two come home, and somebody new joins them."),
        ]),
    ]
}
fn way() -> Vec<Leaf> {
    // What a strange thing does to somebody plain, as the rules would do it.
    let mut run = Run::new(1);
    run.party = run.people.iter().map(|p| p.id).take(PARTY).collect();
    run.people[0].nature = Nature::Brave;
    let pics = [("props/fruit", 0.78), ("props/grave", 1.43), ("props/ring", 1.96), ("props/rope", 0.44)];
    let mut odd: Vec<Row> = THINGS.iter().map(|&t| {
        run.stage = Stage::Strange(t);
        let all = run.deal(run.people[0].id).unwrap_or_default().into_iter().map(|d| match d {
            Deal::Grows(_) => "Whoever eats it grows a part.".into(),
            Deal::Learns(_) => "Whoever climbs in learns a skill of another class.".into(),
            Deal::Heals(_) => "Whoever sleeps in it has all their HP again.".into(),
            d => point(&d.text()),
        }).collect::<Vec<String>>();
        row(Pic::Wide(pics[t as usize].0, pics[t as usize].1), t.name(), all.join(" "))
    }).collect();
    odd.push(row(Pic::Name("goods/chest".into()), "A chest", "Four parts to choose from. You may take one."));
    vec![
        leaf("The way down", format!("An expedition has {} rooms, with a fire in the middle. In the last one waits the Elder.", LAYERS - 1), vec![
            row(icon("beast"), "A fight", format!("{PACK} beasts at first, later one or two more. Who they are and what they have learnt stands on the door.")),
            row(icon("root"), "Two doors", "You go through one of them. The beasts behind the other one are left in peace, and grow."),
            row(icon("lore"), "After a fight", format!("Parts lie on the ground. You may take {}, and one more if no beast got away.", ["none", "one", "two"][TAKE])),
            row(Pic::Name("goods/fire".into()), "The fire", format!("Everybody heals {FIRE} HP and loses 3 fear, whoever is broken is well again, and one of the three learns a skill.")),
            row(icon("watch"), "The night", "It comes after the fire, and when you are home. Every beast you met or passed by gets older, those that got away have learnt, and there are young ones."),
            row(icon("elder"), "The Elder", "It leads the wood. It acts twice in a round, never runs, and nothing moves it. Kill it and a ruin at home can be mended. Then the beast you know best leads the wood."),
            row(Pic::Name("goods/home".into()), "Going home", "Before any two doors you can turn back. The parts and skills stay with your people."),
            row(icon("nature-loyal"), "The next time", format!("The same wood, {TRIPS} expeditions long. The beasts have more HP each time, and they remember you.")),
        ]),
        leaf("The village", format!("Up to {} live here, or {} once the Den stands. {PARTY} of them go down each time.", ["none", "one", "two", "three", "four", "five", "six"][BEDS[0]], ["none", "one", "two", "three", "four", "five", "six"][BEDS[1]]), std::iter::once(row(Pic::Name("goods/home".into()), "A ruin", "When the Elder falls you may mend one. When an expedition is lost, the house that was mended last falls in again."))
            .chain(HOUSES.iter().map(|h| row(Pic::Name("goods/home".into()), format!("The {}, with {}", h.name(), h.who()), point(h.text()))))
            .chain([
                row(icon("nature-stubborn"), "Staying at home", "Whoever goes down keeps their wound. Whoever stays at home for one expedition is rid of it."),
                row(Pic::Wide("props/grave", 1.43), "Somebody new", "While there is a bed left somebody comes to stay after every expedition, and already wears a few parts."),
            ]).collect()),
        leaf("Strange things", "Behind some doors is no beast. One of yours may touch what is there, or nobody. What it would do is shown before you click.", odd),
    ]
}

/// What fits the page you are on, or whatever the mouse lies on.
pub fn about(g: &Game) -> Menu {
    let class = |id: u32| g.run().and_then(|r| r.people.iter().find(|q| q.id == id)).map_or(0, |q| q.class as usize);
    let (n, k) = match g.run().filter(|_| g.page == Page::Run).map(|r| &r.stage) {
        None => (LESSON, 0),
        Some(Stage::Fight(f)) => match g.over.map(|h| (f.on(h), soil(f.board.tile(h), f.fire[h.idx()]))) {
            _ if slot_at(g.mouse).is_some() => (SKILL, g.me().and_then(|u| u.person()).map_or(0, |q| q.class as usize)),
            Some((Some(u), _)) if u.man() => (PEOPLE_, if u.edge() || u.broken { 3 } else { 0 }),
            Some((Some(_), _)) => (BEASTS, 0),
            Some((_, Some(_))) => (GROUND, 0),
            _ => (ROUND, 0),
        },
        Some(Stage::Home | Stage::Spring(_)) => (WAY, 1),
        Some(Stage::Path) => (WAY, 0),
        Some(Stage::Strange(_)) => (WAY, 2),
        Some(Stage::Spoils { parts, .. }) => (PART, match g.hot { Some(Cmd::Take(i)) => Some(i), _ => g.held }.and_then(|i| parts.get(i)).or(parts.first()).map_or(0, |w| w.0 as usize / 2)),
        Some(Stage::Camp) => (SKILL, if let Some(Cmd::Learn(id, _)) = g.hot { class(id) } else { 0 }),
        Some(Stage::Night(_)) => (LEARN, 0),
        Some(Stage::End(_)) => (WAY, 0),
    };
    Menu::Book(n, k)
}
/// The page after this one, and after the last of a chapter the next chapter.
pub fn turn(g: &Game, n: usize, k: usize) -> Menu {
    if k + 1 < chapter(g, n).len() { Menu::Book(n, k + 1) } else { Menu::Book((n + 1) % CHAPTERS.len(), 0) }
}
/// The room for the lines, left and right of the page.
const LEFT: f32 = 396.;
const RIGHT: f32 = 1524.;
/// The book, open at this page.
pub fn draw(p: &mut Canvas, g: &Game, n: usize, k: usize) {
    // Nothing of the page behind it shines through.
    p.rect(800., 450., 1524., 862., INK, 1.);
    p.slab(800., 450., 1524., 862.);
    p.title_left(66., 70., 34., BONE, "How to play");
    for (i, name) in CHAPTERS.iter().enumerate() {
        let y = 134. + 54. * i as f32;
        p.button(204., y, 276., 48., name, Cmd::Open(Menu::Book(i, 0)), false);
        if i == n { wedge(p, vec2(357., y), 26., Vec2::X, GOLD, 1.) }
    }
    p.button(204., 832., 276., 58., "Close", Cmd::Close, true);
    let mut all = chapter(g, n);
    let count = all.len();
    let k = k.min(count - 1);
    let l = all.swap_remove(k);
    p.title_left(LEFT, 70., 34., GOLD, &l.head);
    let mut y = 114.;
    for v in even(&l.say, 118) { p.left(LEFT, y, 20., BONE, v); y += 27. }
    y += 10.;
    if l.room > 0. { labels(p, y + 58.) }
    y += l.room;
    if count > 1 {
        if k > 0 { p.button(1160., 836., 150., 48., "Back", Cmd::Open(Menu::Book(n, k - 1)), false); }
        p.center(1290., 836., 19., GRAY, format!("{} of {count}", k + 1));
        if k + 1 < count { p.button(1430., 836., 180., 48., "Next page", Cmd::Open(Menu::Book(n, k + 1)), false); }
    }
    lines(p, n, &l.rows, y, if count > 1 { 802. } else { 866. });
}
/// Everything in two columns, read from left to right. The lessons stand under each other, each with its button.
fn lines(p: &mut Canvas, n: usize, rows: &[Row], top: f32, low: f32) {
    let cols = if n == LESSON { 1 } else { 2 };
    // In large letters if there is room for them.
    let set = |(px, wide): (f32, usize)| {
        let texts: Vec<Vec<String>> = rows.iter().map(|r| r.text.lines().flat_map(|l| even(l, wide * 2 / cols)).collect()).collect();
        let high: Vec<f32> = texts.chunks(cols).map(|c| c.iter().map(|t| 9. + px * (1. + 1.2 * t.len() as f32)).fold(px * 3.1, f32::max)).collect();
        ((low - top - high.iter().sum::<f32>()) / high.len() as f32, px, texts, high)
    };
    let (gap, px, texts, high) = [(22.5, 43), (20., 49)].map(set).into_iter().find(|s| s.0 > 14.).unwrap_or_else(|| set((17.5, 57)));
    let gap = gap.min(32.);
    let mut y = top + gap * 0.5;
    for (i, two) in rows.chunks(cols).enumerate() {
        for (j, r) in two.iter().enumerate() {
            let s = px * 2.9;
            let (x, at) = (LEFT + 578. * j as f32, y + s * 0.5 + 1.);
            picture(p, &r.pic, x + s * 0.5, at, s, if r.done == Some(false) { 0xc0c0c0 } else { WHITE });
            if r.done == Some(true) { p.glyph(Icon::Check, x + s - 4., at + s * 0.4, 32., 32., GOLD, 1.) }
            p.text(x + s + 16., y + 9., px + 2., GOLD, 1., 1, -1, &r.name);
            for (m, l) in texts[i * cols + j].iter().enumerate() { p.left(x + s + 16., y + 12. + px * (1.05 + 1.2 * m as f32), px, MILK, l) }
            if n == LESSON { p.button(RIGHT - 80., at, 140., 50., "Play", Cmd::Teach(i), false); }
        }
        y += high[i] + gap;
    }
}
fn picture(p: &mut Canvas, pic: &Pic, x: f32, y: f32, s: f32, c: u32) {
    match pic {
        Pic::Name(n) => match n.strip_prefix("icons/") { Some(i) if !i.starts_with("is-") => p.badge(i, x, y, s - 4., c), _ => p.pic(n, x, y, s, s, c, 1.) },
        Pic::Wide(n, k) => p.pic(n, x, y, s * k.min(1.), s / k.max(1.), c, 1.),
        Pic::Part(w) => part_pic(p, *w, x, y, s + 6.),
        Pic::Half => half_heart(p, x, y, s),
        Pic::Way(w) => p.pic(way_pic(*w), x, y, s, s, WHITE, 1.),
        Pic::Head(k) => bust(p, k, x, y, s, -1.),
        Pic::Glyph(i) => p.glyph(*i, x, y, s, s, GOLD, 1.),
        Pic::Thread(c) => {
            p.strand(vec2(x - 28., y), vec2(x + 10., y), 6., *c, 1.);
            wedge(p, vec2(x + 18., y), 24., Vec2::X, *c, 1.);
        }
        Pic::Key(v) => {
            p.slab(x, y, s, 36.);
            p.cap(x, y - 1., 17., BONE, v);
        }
    }
}
/// A large sign, and what each piece of it says.
fn labels(p: &mut Canvas, y: f32) {
    let c = vec2((LEFT + RIGHT) * 0.5, y - 14.);
    let [_, what, _] = example(p, c, 2.6);
    for (x, side, head, text) in [(c.x - 150., 1, "When", "It is the third of them to act."), (c.x + 150., -1, "How hard", "At most 8 damage, if it isn't critical.")] {
        p.text(x, y - 27., 20., GOLD, 1., 1, side, head);
        p.text(x, y - 2., 17.5, MILK, 1., 0, side, text);
    }
    p.text(what.x - 6., y + 52., 20., GOLD, 1., 1, 1, "What");
    p.left(what.x + 4., y + 52., 17.5, MILK, "It will charge.");
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every page of the book as it is written, one after the other: nothing leaves its half or lies on other words, and nothing there is in the game is missing.
    #[test]
    fn the_book_holds_everything_and_every_page_holds_what_it_says() {
        let g = Game::open(std::env::temp_dir().join(format!("nights-book-{}/none.json", std::process::id())));
        let (mut art, mut book) = (Art::new(), String::new());
        for n in 0..CHAPTERS.len() {
            for k in 0..chapter(&g, n).len() {
                let mut p = Canvas::new(&mut art, Vec2::splat(-99.), vec2(1600., 900.), 1.);
                draw(&mut p, &g, n, k);
                let words: Vec<(Rect, String)> = p.words.iter().filter(|w| !w.1.is_empty()).cloned().collect();
                for (i, (r, w)) in words.iter().enumerate() {
                    let half = if r.min.x < 370. { 48. ..362. } else if r.min.x < 960. && r.min.y > 190. && n != LESSON { LEFT - 3. ..LEFT + 578. } else { LEFT - 3. ..RIGHT + 8. };
                    assert!(half.contains(&r.min.x) && half.contains(&r.max.x) && r.min.y > 24. && r.max.y < 878., "{w:?} leaves page {k} of {}", CHAPTERS[n]);
                    for (o, v) in &words[i + 1..] { let both = r.intersect(*o); assert!(both.is_empty() || both.width() < 3. || both.height() < 5., "{w:?} lies on {v:?}, page {k} of {}", CHAPTERS[n]) }
                }
                for (_, w) in words { book += &w; book += " " }
            }
        }
        let mut there: Vec<(&str, String)> = vec![];
        for s in SKILLS { there.push((s.name(), s.text().into())) }
        for x in GIFTS { there.push((x.name(), x.text().into())) }
        for w in WILDS { there.push((w.name(), w.text().into())) }
        for r in RUSES { there.push((r.name(), r.text().into())) }
        for q in QUIRKS { there.push((q.name(), q.text().into())); there.extend(q.how().map(|h| (q.name(), h.into()))) }
        for x in NATURES { there.extend([(x.name(), x.text().into()), (x.name(), low(x.broken()))]) }
        for b in BODIES { there.extend([(b.name(), b.wants().into()), (b.name(), b.against().into())]) }
        for t in TRICKS { there.push((t.name(), low(t.text()))) }
        for t in THINGS { there.push((t.name(), String::new())) }
        for l in LESSONS { there.push((l.name(), l.text().into())) }
        for w in Part::all() { there.push((w.name(), w.text().into())) }
        for (t, burns) in [Tile::Rock, Tile::Water, Tile::Thorn, Tile::Ice, Tile::Pit].map(|t| (t, 0)).into_iter().chain([(Tile::Ground, 2)]) { there.extend(soil(t, burns)) }
        for s in ["Broken", "Asleep", "In the water", "Weak", "Pinned", "Poisoned", "Burning", "Hexed", "Watching", "Braced", "Angry", "Risen"] { there.push((s, String::new())) }
        let missing: Vec<_> = there.iter().filter(|(name, text)| !book.contains(name) || !book.contains(text.as_str())).collect();
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
