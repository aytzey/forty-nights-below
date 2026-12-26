//! The expedition outside of its fights: who goes, the doors, what lies on the ground, strange things, the fire, and how it ends.
use crate::{battle::skill_icon, dress::*, game::*, kit::*, pages::*, paint::*};
use nights_rules::*;

/// One of yours, standing, with everything that has grown.
pub fn person(p: &mut Canvas, g: &Game, q: &Person, x: f32, y: f32, k: f32) {
    let kind = Kind::Person(*q);
    let (sheet, h) = wear(&kind, p.art);
    ground_shadow(p, x, y, 110. * k, 1.);
    dressed(p, &figure(sheet, x, y, h * k, 1., g.now), &kind);
}
pub fn beast(p: &mut Canvas, g: &Game, b: &Beast, x: f32, y: f32, k: f32) {
    let kind = Kind::Beast(*b);
    let (sheet, h) = wear(&kind, p.art);
    ground_shadow(p, x, y, 110. * k, 1.);
    dressed(p, &figure(sheet, x, y, h * k, -1., g.now), &kind);
}
/// What somebody is, in few words.
fn about(p: &mut Canvas, q: &Person, x: f32, y: f32) {
    p.title(x, y, 30., BONE, q.name());
    p.center(x, y + 30., 18., GRAY, format!("{}, {} of {} HP, {} fear", q.class.name(), q.hp, q.max_hp(), q.fear));
    p.center(x, y + 56., 18., MILK, format!("{}, {}, {}", q.nature.name(), q.good.name(), q.flaw.name()));
    for (i, w) in q.worn().enumerate() { p.center(x, y + 80. + 21. * i as f32, 17., TEAL, w.name()) }
}
pub fn party(p: &mut Canvas, g: &Game, run: &Run) {
    let elder = run.herd.iter().find(|b| b.id == run.elder).unwrap();
    desk(p, "fields/stones", &format!("Expedition {}", run.trip), &format!("{} leads the wood: a {}.", elder.name(), elder.kind()));
    for (i, q) in run.people.iter().enumerate() {
        let x = 400. + 400. * i as f32;
        person(p, g, q, x, 470., 1.4);
        about(p, q, x, 520.);
        for (k, s) in q.skills.iter().enumerate() {
            let at = vec2(x - 105. + 70. * k as f32, 720.);
            p.pic(&skill_icon(*s), at.x, at.y, 58., 58., WHITE, 1.);
            if p.inside(at.x, at.y, 58., 58.) { p.tip = Some((s.name().into(), s.text().into())) }
        }
    }
    p.button(800., 830., 320., 78., "Go down", Cmd::Next, true);
}
pub fn path(p: &mut Canvas, g: &Game, run: &Run) {
    desk(p, "fields/wood", if run.doors().len() > 1 { "Which way?" } else { "The last door" }, &light(run));
    let n = run.doors().len();
    for (i, r) in run.doors().to_vec().iter().enumerate() {
        let x = 800. + (i as f32 - (n - 1) as f32 * 0.5) * 660.;
        let over = p.hit(x, 440., 600., 480., Cmd::Door(i));
        p.card(x, 440., 600., 480., over);
        match r {
            Room::Beasts(_) => {
                let pack = run.pack(r);
                for (k, b) in pack.iter().enumerate() {
                    let at = x + (k as f32 - (pack.len() - 1) as f32 * 0.5) * 150.;
                    beast(p, g, b, at, 440., 0.95);
                    lines(p, at, 480., 17., if b.named() { GOLD } else { MILK }, &wrap(&if b.named() { format!("{} {}", b.name(), b.kind()) } else { b.kind() }, 14));
                }
            }
            Room::Strange(t) => { p.title(x, 380., 34., BONE, t.name()); p.whisper(x, 440., 22., MILK, 1., t.text()) }
            Room::Chest => { p.title(x, 380., 34., BONE, "A bag"); p.whisper(x, 440., 22., MILK, 1., "Somebody was here before you.") }
        }
    }
    people_row(p, run, 790.);
    p.button(1470., 850., 200., 56., "Turn round", Cmd::Back, false);
}
pub fn light(run: &Run) -> String {
    match run.light { 0 => "The lantern is out.".into(), 1 => "One flame left.".into(), n => format!("{n} flames left.") }
}
fn people_row(p: &mut Canvas, run: &Run, y: f32) {
    let all: Vec<&Person> = run.alive().collect();
    for (i, q) in all.iter().enumerate() {
        let x = 800. + (i as f32 - (all.len() - 1) as f32 * 0.5) * 300.;
        p.center(x, y, 22., BONE, q.name());
        p.center(x, y + 24., 17., GRAY, format!("{} of {} HP, {} fear", q.hp, q.max_hp(), q.fear));
    }
}
pub fn spoils(p: &mut Canvas, g: &Game, run: &Run, parts: &[Part], take: usize, away: &[Beast]) {
    let line = match away.len() { 0 => format!("Take {take}."), _ => format!("Take {take}. {} got away.", away.iter().map(|b| b.name()).collect::<Vec<_>>().join(", ")) };
    desk(p, "fields/wood", if parts.is_empty() { "Nothing is left of them" } else { "What is left of them" }, &line);
    for (i, w) in parts.iter().enumerate() {
        let x = 800. + (i as f32 - (parts.len() - 1) as f32 * 0.5) * 290.;
        let over = p.hit(x, 300., 270., 260., Cmd::Take(i));
        p.card(x, 300., 270., 260., over || g.held == Some(i));
        p.stamp(&format!("parts/{}", w.0.name().to_lowercase()), Some(cut(w.1)), x, 240., 110., 110., 0., WHITE, 1.);
        p.title(x, 312., 24., GOLD, w.name());
        lines(p, x, 344., 17., MILK, &wrap(w.text(), 28));
    }
    for (i, q) in run.alive().enumerate() {
        let x = 400. + 400. * i as f32;
        person(p, g, q, x, 660., 1.1);
        about(p, q, x, 700.);
        if g.held.is_some() { p.hit(x, 640., 260., 360., Cmd::Sew(q.id)); }
    }
    p.button(1470., 850., 200., 56., if parts.is_empty() { "Go on" } else { "Leave it" }, Cmd::Pass, parts.is_empty());
}
/// The cell of a part on the sheet of its body.
pub fn cut(p: Place) -> Rect {
    let x = p as usize as f32 * 256.;
    Rect::new(x, 0., x + 256., 256.)
}
pub fn strange(p: &mut Canvas, g: &Game, run: &Run, t: Thing) {
    desk(p, "fields/wood", t.name(), t.text());
    let name = ["fruit", "grave", "ring", "water", "rope"][t as usize];
    let size = p.art.size(&format!("props/{name}"));
    p.pic(&format!("props/{name}"), 800., 300., 280. * size.x / size.y, 280., WHITE, 1.);
    for (i, q) in run.alive().enumerate() {
        let x = 400. + 400. * i as f32;
        person(p, g, q, x, 620., 1.);
        match run.deal(q.id) {
            Some(all) => {
                p.button(x, 680., 300., 60., &format!("{} touches it", q.name()), Cmd::Touch(q.id), false);
                lines(p, x, 734., 18., MILK, &all.iter().map(|d| d.text()).collect::<Vec<_>>());
            }
            None => p.center(x, 680., 20., GRAY, format!("{} won't touch it", q.name())),
        }
    }
    p.button(1470., 850., 200., 56., "Leave it", Cmd::Pass, false);
}
pub fn camp(p: &mut Canvas, g: &Game, run: &Run) {
    desk(p, "fields/stones", "The fire", "One thing for everybody. Then it is night.");
    for (i, q) in run.alive().enumerate() {
        let x = 400. + 400. * i as f32;
        person(p, g, q, x, 480., 1.2);
        about(p, q, x, 520.);
    }
    for (i, &r) in RESTS.iter().enumerate() {
        let x = 400. + 400. * i as f32;
        p.button(x, 750., 340., 80., r.name(), Cmd::Rest(r), true);
        p.center(x, 812., 19., MILK, r.text());
    }
}
pub fn end(p: &mut Canvas, g: &Game, run: &Run, fate: Fate) {
    let elder = run.herd.iter().find(|b| b.id == run.elder).map(|b| b.name()).unwrap_or_default();
    let (head, line) = match fate {
        Fate::Won => ("The Elder is dead", "The wood is quiet. Not for long.".to_string()),
        Fate::Lost => ("Nobody came back", format!("{elder} is still down there. It grows.")),
        Fate::Back => ("Home again", format!("{elder} is still down there. It grows.")),
    };
    desk(p, "fields/ridge", head, &line);
    for (i, q) in run.people.iter().enumerate() {
        let x = 400. + 400. * i as f32;
        if q.dead { p.pic("props/grave", x, 420., 200., 200., WHITE, 1.) } else { person(p, g, q, x, 500., 1.3) }
        p.title(x, 560., 28., if q.dead { GRAY } else { BONE }, q.name());
    }
    p.center(800., 680., 22., MILK, format!("{} beasts killed, {} got away", run.kills, run.fled));
    p.button(800., 790., 380., 80., if fate == Fate::Lost { "Send three more" } else { "Go down again" }, Cmd::Next, true);
}
