//! How an expedition ends: what became of everybody, what is down there because of it, and who goes next.
use crate::{card, dress::*, game::*, icon, kit::*, night::{called, count, thing}, pages::{figure, ground_shadow, list, room, sign}, paint::*, show::Cue, sound::{Mood, voice}};
use nights_rules::*;

/// The Elder of this expedition as it is now, and whoever struck it down, if somebody did.
fn elder(run: &Run) -> Option<(Beast, Option<u32>)> {
    run.feats.iter().find_map(|f| if let Feat::Slew(b) = f.1 { Some((b, Some(f.0))) } else { None }).or_else(|| Some((*run.herd.iter().find(|b| b.id == run.elder)?, None)))
}
/// Whoever got away this time and still lives: the Elder first, then who killed one of yours, then those you know best.
fn below(run: &Run) -> Vec<Beast> {
    let mut all: Vec<Beast> = run.herd.iter().filter(|b| run.gone.contains(&b.id)).copied().collect();
    all.sort_by_key(|b| (b.id != run.elder, b.killed.is_none(), std::cmp::Reverse(b.away), b.id));
    all
}
fn name_of(run: &Run, id: u32) -> Option<&'static str> {
    run.people.iter().find(|p| p.id == id).map(|p| p.name())
}

// ---- what became of everybody

/// What somebody brought home that was not there before.
fn grown(p: &Person, run: &Run) -> Vec<Part> {
    let had = run.began.iter().find(|q| q.id == p.id);
    p.worn().filter(|w| had.is_none_or(|q| !q.has(*w))).collect()
}
fn killed(p: &Person, run: &Run) -> usize {
    (p.kills - run.began.iter().find(|q| q.id == p.id).map_or(0, |q| q.kills.min(p.kills))) as usize
}
/// Everything that could be said about somebody now, the most telling first. Only what really happened.
fn lines(p: &Person, run: &Run) -> Vec<String> {
    let mine = |f: &dyn Fn(&Feat) -> bool| run.feats.iter().filter(|x| x.0 == p.id && f(&x.1)).count();
    let slew = run.feats.iter().find_map(|x| if let Feat::Slew(b) = x.1 && x.0 == p.id { Some(b.name()) } else { None });
    let (edge, rose, broke) = (mine(&|f| *f == Feat::Edge), mine(&|f| *f == Feat::Rose), mine(&|f| *f == Feat::Broke));
    let (new, kills) = (grown(p, run), killed(p, run));
    let mut all: Vec<Option<String>> = vec![];
    let mut say = |it: bool, text: String| all.push(it.then_some(text));
    if p.dead {
        let by = run.feats.iter().rev().find_map(|x| if let Feat::Fell(_, by) = x.1 && x.0 == p.id { Some(by) } else { None }).flatten();
        if let Some(e) = slew { say(true, format!("Took {e} along.")) }
        if let Some(b) = by {
            let lives = run.herd.iter().any(|o| o.id == b.id);
            say(lives, format!("{} did it. It is still down there.", b.name()));
            say(!lives, format!("{} did it. It is dead too.", crate::night::capital(&called(&Beast { killed: None, ..b }))));
        }
        say(p.trips > 1, format!("Came home {} times. Not this time.", count(p.trips as usize).to_lowercase()));
        say(kills > 2, format!("Killed {} before that.", count(kills).to_lowercase()));
        say(p.trips == 0, "It was the first time down.".into());
        say(true, "The wood itself did it.".into());
        return all.into_iter().flatten().collect();
    }
    if let Some(e) = slew { say(true, format!("Struck down {e}. Talks of nothing else.")) }
    say(p.mark == Some(Quirk::OtherHalf) && run.trio().any(|q| q.dead), "Still sets out three cups.".into());
    say(rose > 0 && edge > 0, "Was nearly dead and more afraid than ever. Got up anyway.".into());
    say(edge > 1, format!("Stood on the Edge {}. Is still standing.", if edge == 2 { "twice".into() } else { format!("{} times", count(edge).to_lowercase()) }));
    say(broke > 0, match p.nature {
        Nature::Coward => "Ran. Came back. Nobody mentions it.",
        Nature::Hothead => "Saw red and hit whoever stood nearest.",
        Nature::Joker => "Laughed at the wrong moment.",
        Nature::Loyal => "Held somebody's hand and forgot the beasts.",
        Nature::Greedy => "Counted coins in the middle of it. There are seven.",
        Nature::Stubborn => "Sat down in the middle of it. Got up later.",
        Nature::Brave => "Was afraid once. Says it was the dark.",
    }.into());
    say(edge > 0, "Stood at 0 HP. Walked home all the same.".into());
    say(rose > 0, "Was afraid enough for three. Then not at all.".into());
    say(new.len() > 2, "Has trouble with doors now.".into());
    say(kills > 4, format!("Killed {}. Cleaned the {} for an hour.", count(kills).to_lowercase(), ["bow", "hammer", "staff"][p.class as usize]));
    if let Some(w) = new.first() {
        let name = w.name();
        say(true, match w.1 {
            Place::Tail => format!("Has a {name}. Sits differently."),
            Place::Eyes => format!("Has {name}. Children look away first."),
            Place::Head => "Changed above the neck. Buys no more hats.".into(),
            Place::Arm => "Shakes hands with the other hand now.".into(),
            Place::Leg => "Threw the old boots away. Both of them.".into(),
            Place::Back => format!("Sleeps on the belly because of the {name}."),
        });
    }
    say(p.hp == p.max_hp(), "Not a scratch. The others noticed.".into());
    say(p.hp * 3 <= p.max_hp(), "Needs a month in bed. Gets a night.".into());
    say(p.is(Quirk::Hums), "Hummed all the way home.".into());
    say(p.is(Quirk::TooTall), "Hit every root on the way up.".into());
    say(p.is(Quirk::SweetTooth), "Ate the last of the cake. Admits nothing.".into());
    say(kills == 0, "Killed nobody. Carried the bread.".into());
    say(true, match p.nature {
        Nature::Coward => "Was first up the stairs.",
        Nature::Hothead => "Wants to go back down right now.",
        Nature::Joker => "Tells it as a funny story.",
        Nature::Loyal => "Won't go home before the others do.",
        Nature::Greedy => "Went back for a coin. Found it.",
        Nature::Stubborn => "Says it was no trouble at all.",
        Nature::Brave => "Looked back once, on the stairs.",
    }.into());
    say(true, "Is home. That's more than most.".into());
    all.into_iter().flatten().collect()
}
/// One line for each of them, and never the same twice.
fn epilogue(run: &Run) -> Vec<String> {
    let mut said: Vec<String> = vec![];
    for p in run.trio() {
        let all = lines(p, run);
        let line = all.iter().find(|l| !said.contains(l)).or(all.first()).cloned().unwrap_or_default();
        said.push(line);
    }
    said
}
fn heads(run: &Run, fate: Fate) -> (String, String) {
    let Some((e, by)) = elder(run) else { return ("Home again".into(), String::new()) };
    let what = e.kind().to_lowercase();
    match (fate, by) {
        (Fate::Won, Some(by)) => ("The Elder is dead".into(), format!("{}, a {what}. {} struck it down.", e.name(), name_of(run, by).unwrap_or("The wood"))),
        (Fate::Won, None) => ("The Elder is dead".into(), "The wood is quiet. Not for long.".into()),
        (Fate::Lost, _) => {
            // Whoever fell last let the others go.
            let last = run.trio().find(|p| p.dead).map_or("Nobody", |p| p.name());
            let up: Vec<String> = run.trio().filter(|p| !p.dead).map(|p| p.name().into()).collect();
            let so = if by.is_some() { "is dead too" } else { "is still down there" };
            (format!("{last} stayed behind"), format!("{last} held the stairs until {} were up. {} {so}.", list(&up), e.name()))
        }
        // The last fight can end without an end.
        (Fate::Back, _) if run.layer >= LAYERS => ("It is still alive".into(), format!("So are you. {} remembers both.", e.name())),
        (Fate::Back, _) => ("You turned back".into(), format!("{} heard you leave. It has all night.", e.name())),
    }
}

// ---- the page

/// When whoever leads the wood falls, stands up or opens its eyes.
const ROAR: f32 = 1.5;
/// Where the three stand, and where the Elder does.
const SPOTS: [f32; 3] = [236., 560., 884.];
const FEET: f32 = 556.;
const LAIR: Vec2 = vec2(1290., 580.);

/// What sounds when, in seconds since the page opened.
pub fn cues(run: &Run, fate: Fate) -> Vec<(f32, Cue)> {
    let cry = elder(run).map_or(("ruh", 0.4, 1.), |e| { let c = voice(&e.0, if e.1.is_some() { Mood::Hurt } else { Mood::Call }); (c.0, 0.8, c.1 * 0.8) });
    match fate {
        Fate::Won => vec![(0.3, cry), (0.75, ("thud", 1., 0.6)), (1.1, ("triumph", 0.8, 1.)), (6., ("birds", 0.5, 1.))],
        Fate::Lost => vec![(0.3, ("stone", 0.7, 0.9)), (0.6, ("stone", 0.7, 0.8)), (0.9, ("stone", 0.7, 0.7)), (ROAR - 0.1, cry), (ROAR, ("thud", 0.9, 0.6))],
        Fate::Back => vec![(0.2, ("step", 0.5, 1.)), (0.5, ("step", 0.5, 0.9)), (0.8, ("step", 0.5, 1.)), (ROAR, (cry.0, 0.4, cry.2))],
    }
}
pub fn draw(p: &mut Canvas, g: &Game, run: &Run, fate: Fate) {
    let t = g.t;
    p.backdrop(match fate { Fate::Won => "fields/end-dawn", Fate::Lost => "fields/end-dark", Fate::Back => "fields/down" }, 0., WHITE);
    let light = match fate {
        Fate::Won => Light { room: vec3(1., 0.92, 0.95), sun: 0.3, lamps: vec![(vec2(1190., 170.), 900., 0.5, 0xffb45a)], ..default() },
        Fate::Lost => Light { room: vec3(0.72, 0.84, 1.1), lamps: vec![(vec2(LAIR.x, 420.), 620., 0.9 * span(t, ROAR - 0.4, 0.5), 0xff7a4c), (vec2(400., 160.), 700., 0.5, 0xbfe0ff)], ..default() },
        Fate::Back => Light { room: vec3(0.86, 0.94, 1.1), lamps: vec![(vec2(500., 330.), 640., 1., 0xffb45a), (vec2(LAIR.x, 440.), 600., 0.5 * span(t, ROAR - 0.4, 0.5), 0x6fd8c8)], ..default() },
    };
    p.light(&Light { sky: -999., grade: 0.2, ..light.clone() });
    if fate == Fate::Won { p.embers(vec2(1190., 300.), 5, g.now) }
    // The sun stands right behind the words.
    for _ in 0..1 + (fate == Fate::Won) as i32 { p.glyph(Icon::ShadeTop, 800., 80., 5000., 320., INK, 0.9) }
    p.glyph(Icon::ShadeBottom, 800., 720., 5000., 420., INK, 0.96);
    p.foot(790., 220., 0.96);
    p.hour = Some(light);
    let shake = if t < ROAR { 0. } else { (-(t - ROAR) * 9.).exp() } * if fate == Fate::Back { 0. } else { 1. };
    if !g.save.still { p.off = vec2((g.now * 91.).sin(), (g.now * 77.).cos()) * 8. * shake }
    lair(p, g, run, fate, t);
    let said = epilogue(run);
    for (i, q) in run.trio().enumerate() { one(p, g, run, q, SPOTS[i.min(2)], t - 0.3 * i as f32) }
    p.off = Vec2::ZERO;
    let (head, line) = heads(run, fate);
    p.murmur(800., 22., 16., GRAY, span(t, 0.1, 0.4), format!("Expedition {}", run.trip));
    dark(p, 800., 122., 90. + 13. * line.len() as f32, 80.);
    p.whisper(800., 66., 58., if fate == Fate::Lost { CORAL } else { BONE }, span(t, 0.1, 0.4), head);
    p.whisper(800., 122., 25., GOLD, span(t, 0.5, 0.4), line);
    for (i, (q, l)) in run.trio().zip(&said).enumerate() { told(p, run, q, SPOTS[i.min(2)], l, span(t, 0.5 + 0.3 * i as f32, 0.3)) }
    // What the night will make of it is known already, if one looks.
    let mut then = run.clone();
    then.wake();
    let mut look = run.trio().zip(SPOTS).filter(|(q, x)| !q.dead && p.inside(*x, 420., 200., 280.)).map(|(q, x)| (Kind::Person(*q), x)).next();
    if let Some((e, _)) = elder(run) && p.inside(LAIR.x, 430., 420., 300.) { look = Some((Kind::Beast(e), LAIR.x)) }
    look = still_there(p, run, &then, fate, span(t, ROAR + 0.3, 0.4)).or(look);
    look = go(p, g, &then, run, span(t, ROAR + 0.6, 0.4)).or(look);
    // The card opens beside whoever is under the cursor.
    if let Some((k, x)) = look { card::before(p, run, &k, if x < 800. { x + 330. } else { x - 400. }) }
}
/// Something soft and dark behind words, so that they can be read on any painting.
fn dark(p: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    for _ in 0..2 { p.pic("gen/glow", x, y, w * 1.5, h * 1.6, 0x030a12, 0.8) }
}
/// Somebody of yours: walks in, or has a grave.
fn one(p: &mut Canvas, g: &Game, run: &Run, q: &Person, x: f32, t: f32) {
    if q.dead {
        // It rises out of the ground.
        let k = ease((t - 0.2) / 0.25);
        if k <= 0. { return }
        let (w, h) = (316., 247.);
        ground_shadow(p, x, FEET, 300. * k, k);
        let light = p.falls(vec2(x, FEET)).map_or((Vec3::ONE, Lamp::default()), |l| l);
        p.lit("props/mound", x, FEET + 8. - h * k * 0.5, w, h * k, false, light.0, light.1, 0.);
        let on = run.graves.iter().find(|b| b.who.id == q.id).map_or(run.trip, |b| b.trip);
        let y = FEET + 8. - h * 0.635;
        p.text(x + 4., y - 9., 27., 0x1e0f05, span(k, 0.8, 0.2), 2, 0, q.name());
        p.text(x + 4., y + 16., 15., 0x3a2210, span(k, 0.8, 0.2), 1, 0, format!("Expedition {on}"));
        return;
    }
    let kind = Kind::Person(*q);
    let (sheet, h) = wear(&kind, p.art);
    let k = (t / 0.8).clamp(0., 1.);
    let mut f = figure(sheet, x - 260. * (1. - ease(k)), FEET, h * 1.62, 1., g.now);
    if k < 1. { walk(&mut f, None, 2.5 * k) }
    // Whoever was hurt badly doesn't stand quite straight.
    else if q.hp * 3 <= q.max_hp() { f.lean = 0.05; f.squash = 0.97 }
    f.fade = span(k, 0., 0.3);
    ground_shadow(p, f.x, FEET, 190., f.fade);
    let lamp = p.falls(vec2(f.x, f.y)).map_or(f.lamp, |l| l.1);
    p.shade(&Puppet { lamp, ..f.clone() }, FEET - 3., 0.4 * f.fade);
    dressed(p, &f, &kind);
}
/// Two lines of about the same length, never one word alone.
fn even(line: &str) -> Vec<String> {
    let n = wrap(line, 34).len();
    (12..=34).map(|w| wrap(line, w)).find(|l| l.len() == n).unwrap_or_default()
}
/// What became of them, under their feet: the name, one line, and what they have to show for it.
fn told(p: &mut Canvas, run: &Run, q: &Person, x: f32, line: &str, a: f32) {
    if a > 0.05 { p.pic("gen/glow", x, 645., 470., 250., 0x030a12, 0.9 * a) }
    if !q.dead { p.whisper(x, 590., 30., BONE, a, q.name()) }
    for (i, l) in even(line).iter().enumerate() { p.murmur(x, 620. + 23. * i as f32, 18., MILK, a, l) }
    let n = killed(q, run);
    let kills = if n == 0 { "killed nobody".into() } else { format!("{n} killed") };
    let fell = run.feats.iter().rev().find_map(|f| if let Feat::Fell(l, _) = f.1 && f.0 == q.id { Some(l) } else { None });
    let hp = match fell { Some(l) => format!("fell in room {}", room(l)), None => format!("{} of {} HP left", q.hp, q.max_hp()) };
    p.murmur(x, 672., 16., GRAY, a, format!("{kills}, {hp}"));
    if q.dead || a < 0.5 { return }
    let new = grown(q, run);
    // A mark for life that this expedition has left, then the parts.
    let mark = q.mark.filter(|_| run.began.iter().all(|o| o.id != q.id || o.mark.is_none()));
    let left = x - (new.len() + mark.is_some() as usize) as f32 * 24.;
    if let Some(m) = mark { sign(p, &icon::quirk(m), left + 24., 704., 40., m.name(), m.text()) }
    for (i, w) in new.iter().enumerate() {
        let at = vec2(left + 24. + (i + mark.is_some() as usize) as f32 * 48., 704.);
        p.glyph(Icon::Dot, at.x, at.y, 50., 50., INK, 0.8);
        part_pic(p, *w, at.x, at.y, 40.);
        if p.inside(at.x, at.y, 48., 48.) { p.tip = Some((w.name().into(), w.text().into())) }
    }
}
/// The Elder: it falls, or it comes to see who is left, or it waits in the dark with everybody who got away.
fn lair(p: &mut Canvas, g: &Game, run: &Run, fate: Fate, t: f32) {
    let Some((e, by)) = elder(run) else { return };
    let kind = Kind::Beast(Beast { elder: e.elder && (by.is_none() || t < 0.45), ..e });
    let (sheet, h) = wear(&kind, p.art);
    let k = 2.05 * (232. / h).clamp(0.9, 1.1);
    let mut f = figure(sheet, LAIR.x, LAIR.y, h * k, -1., g.now);
    if by.is_some() {
        scene(&mut f, false, t, &[(-9., 0.1, Pose::Wind), (0.3, 0.1, Pose::Hurt), (0.55, 0.24, Pose::Down)]);
        f.squash = thump(t - 0.78, 0.12);
        (f.t, f.sway, f.breath) = (0., 0., 0.);
        (f.grey, f.tint) = (0.55 * span(t, 0.9, 0.8), blend(WHITE, 0xa9b0bc, span(t, 0.9, 0.8)));
    } else {
        // The others stand behind it. In the dark one sees their eyes first.
        let pack: Vec<Beast> = below(run).into_iter().filter(|b| b.id != e.id).take(4).collect();
        for (i, b) in pack.iter().enumerate().rev() {
            let at = vec2(LAIR.x + [-150., 170., -250., 245.][i], LAIR.y - [58., 66., 96., 100.][i]);
            let (sheet, h) = wear(&Kind::Beast(*b), p.art);
            let a = span(t, ROAR - 0.7 + 0.15 * i as f32, 0.4);
            let f = Puppet { fade: a, tint: 0x3c4c66, glow: (0x9fe8d8, 0.5 * a), ..figure(sheet, at.x, at.y, h * 1.3, -1., g.now) };
            ground_shadow(p, at.x, at.y, f.h * 0.6, a);
            dressed(p, &f, &Kind::Beast(*b));
        }
        let come = ease((t - ROAR + 0.8) / 0.8);
        f.x += 240. * (1. - come);
        f.fade = span(come, 0., 0.4);
        if come < 1. { walk(&mut f, Some(e.body), 2. * come) } else {
            scene(&mut f, false, t - ROAR, &[(-9., 0.1, Pose::Rest), (0., 0.12, Pose::Wind), (0.12, 0.06, Pose::Call), (1.1, 0.2, Pose::Rest)]);
            f.squash = thump(t - ROAR, 0.1);
        }
        let glow = span(t, ROAR, 0.3);
        (f.glow, f.tint) = if fate == Fate::Lost { ((CORAL, 0.8 * glow), WHITE) } else { ((0x9fe8d8, 0.8 * glow), 0xb4c4d8) };
    }
    ground_shadow(p, f.x, LAIR.y, f.h * 0.6, f.fade);
    let lamp = p.falls(vec2(f.x, f.y)).map_or(f.lamp, |l| l.1);
    p.shade(&Puppet { lamp, ..f.clone() }, LAIR.y - 3., 0.42 * f.fade);
    dressed(p, &f, &kind);
    // Its crown rolls off.
    if by.is_some() {
        let high = LAIR.y - f.h * crown(&kind) - 26.;
        // As large as it was on its head.
        let size = 1.05 * trunk(e.body) * f.h;
        let fall = ((t - 0.5) / 0.45).clamp(0., 1.);
        let cell = Some(Rect::new(7. * 256. + 1., 1., 8. * 256. - 1., 255.));
        p.stamp("parts/wild", cell, LAIR.x - 60. - 190. * fall, high + (LAIR.y - 20. - high) * fall * fall, size, size, -2.7 * fall, WHITE, span(t, 0.3, 0.15));
    }
    let a = span(t, if by.is_some() { 0.9 } else { ROAR }, 0.3);
    let was = run.led.filter(|w| by.is_none() && w.id == e.id && w.kind() != e.kind());
    // Whoever lies there lies lower than whoever stands.
    let y = if by.is_some() { 640. } else { 618. };
    p.pic("gen/glow", LAIR.x, y + 27., 520., 200., 0x030a12, 0.95 * a);
    p.whisper(LAIR.x, y, 30., if by.is_some() { MILK } else { GOLD }, a, e.name());
    p.murmur(LAIR.x, y + 30., 18., MILK, a, e.kind());
    if let Some(w) = was { p.murmur(LAIR.x, y + 56., 16., GRAY, a, format!("When you went in it was a {}", w.kind().to_lowercase())) }
}
/// Those who got away, by name, and what is between them and you. Returns whoever is under the cursor.
fn still_there(p: &mut Canvas, run: &Run, then: &Run, fate: Fate, a: f32) -> Option<(Kind, f32)> {
    if a < 0.05 { return None }
    let all = below(run);
    let leads = then.herd.iter().find(|b| b.id == then.elder).map(|b| b.name()).unwrap_or_default();
    // What hurt them most is what the night is about.
    let about = match &then.stage { Stage::Night(d) => d.lesson, _ => None }.map(|w| w.name().to_lowercase());
    let head = match (all.len(), fate, about) {
        (0, Fate::Won, _) => format!("Nobody got away. {} still live down there, and {leads} leads them now.", count(run.herd.len())),
        (0, ..) => format!("Nobody got away. {} still live down there.", count(run.herd.len())),
        (n, Fate::Won, w) => format!("You will meet {} again. {leads} leads the wood now{}.", if n == 1 { "it" } else { "them" }, w.map_or(String::new(), |w| format!(", and thinks about {w}"))),
        (n, _, w) => {
            let (it, thinks) = if n == 1 { ("it", "it thinks") } else { ("them", "they think") };
            format!("You will meet {it} again.{}", w.map_or(String::new(), |w| format!(" Tonight {thinks} about {w}.")))
        }
    };
    let left = 66.;
    p.text(left, 752., 22., GOLD, a, 2, -1, head);
    let mut look = None;
    let shown = all.len().min(6);
    for (i, b) in all[..shown].iter().enumerate() {
        let (x, y) = (left + 42. + 118. * i as f32, 812.);
        // Whoever killed one of yours has a red frame.
        if b.killed.is_some() { p.rect(x, y, 90., 90., CORAL, a) }
        bust(p, &Kind::Beast(*b), x, y, 80., 1.);
        if let Some(w) = b.sore() { thing(p, Some(w), vec2(x + 36., y + 4.), 50., 0., a) }
        p.murmur(x, y + 54., 16., if b.id == then.elder { GOLD } else { MILK }, a, b.name());
        let (c, what) = match (b.killed, b.away) {
            (Some(n), _) => (CORAL, format!("killed {}", PEOPLE[n as usize % PEOPLE.len()])),
            (_, 0 | 1) => (GRAY, "got away".into()),
            (_, 2) => (GRAY, "away twice".into()),
            (_, n) => (GRAY, format!("away {n} times")),
        };
        p.murmur(x, y + 72., 14., c, a, what);
        if p.inside(x, y, 84., 84.) { look = Some((Kind::Beast(*b), x)) }
    }
    if all.len() > shown { p.text(left + 118. * shown as f32, 812., 22., MILK, a, 1, -1, format!("+{}", all.len() - shown)) }
    look
}
/// What this has changed at home, who has come there, and the way there.
fn go(p: &mut Canvas, g: &Game, then: &Run, run: &Run, a: f32) -> Option<(Kind, f32)> {
    let new = then.people.iter().find(|q| run.people.iter().all(|o| o.id != q.id));
    let over = matches!(then.stage, Stage::Spring(_));
    let said: Vec<String> = [
        (then.mend > run.mend).then(|| "A ruin can be mended.".to_string()),
        then.fell.map(|h| format!("The {} has fallen in.", h.name())),
        new.map(|q| format!("{} has come to stay.", q.name())),
    ].into_iter().flatten().collect();
    let text = if over { "That was the last expedition.".into() } else if said.is_empty() { "Home is as you left it.".into() } else { said.join(" ") };
    let mut look = None;
    if a > 0.3 {
        p.text(1530., 752., 22., if then.fell.is_some() { CORAL } else { GOLD }, a, 2, 1, text);
        if let Some(q) = new {
            const X: f32 = 1110.;
            p.rect(X, 812., 84., 84., GOLD, a);
            bust(p, &Kind::Person(*q), X, 812., 80., 1.);
            p.murmur(X, 866., 16., GOLD, a, q.name());
            if p.inside(X, 812., 82., 82.) { look = Some((Kind::Person(*q), X)) }
        }
    }
    // It breathes, a little.
    let pulse = 0.5 + 0.5 * (g.now * 2.2).sin();
    p.glow(1362., 822., 520., GOLD, 0.16 * a * pulse);
    p.button(1362., 822., 340., 86., if over { "The last morning" } else { "Go home" }, Cmd::Next, true);
    look
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everybody_gets_a_line_of_their_own_that_fits() {
        crate::night::tests::woods(|run| {
            let Stage::End(fate) = run.stage else { return };
            let all = epilogue(run);
            for (i, l) in all.iter().enumerate() {
                assert!(!l.is_empty() && matches!(even(l).len(), 1 | 2), "{l}");
                assert!(run.trio().nth(i).unwrap().dead || !all[..i].contains(l), "{all:?}");
            }
            for (_, c) in cues(run, fate) { assert!(crate::night::tests::sounds(c.0), "{}", c.0) }
            let (head, line) = heads(run, fate);
            assert!(head.len() < 24 && !line.is_empty() && line.len() < 90, "{line}");
            assert!(below(run).iter().all(|b| run.herd.iter().any(|o| o.id == b.id)));
        });
    }
}
