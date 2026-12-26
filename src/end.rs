//! How an expedition ends: what became of everybody, and who waits below now.
use crate::{game::*, pages::*, paint::*, road::person, show::Cue};
use nights_rules::*;

/// What sounds when, in seconds since the page opened.
pub fn cues(_: &Run, _: Fate) -> Vec<(f32, Cue)> {
    vec![]
}
pub fn draw(p: &mut Canvas, g: &Game, run: &Run, fate: Fate) {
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
