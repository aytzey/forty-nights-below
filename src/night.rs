//! The wood's turn: who grew, and what was born.
use crate::{game::*, pages::*, paint::*, road::beast, show::Cue};
use nights_rules::*;

/// What sounds when, in seconds since the page opened.
pub fn cues(_: &Dusk) -> Vec<(f32, Cue)> {
    vec![(0.3, ("evolve", 0.6, 1.)), (1.6, ("born", 0.5, 1.))]
}
/// Where a click leads: to a later moment of the night. None: it is over.
pub fn next(_: &Dusk, _: f32) -> Option<f32> {
    None
}
pub fn draw(p: &mut Canvas, g: &Game, d: &Dusk) {
    desk(p, "fields/wood", "The wood's turn", &d.lesson.map_or("They saw nobody.".into(), |w| format!("{} hurt them most. Their young have {}.", w.name(), w.answer().name())));
    let row = |p: &mut Canvas, all: &[(Beast, String)], y: f32| for (i, (b, t)) in all.iter().take(7).enumerate() {
        let x = 800. + (i as f32 - (all.len().min(7) - 1) as f32 * 0.5) * 210.;
        beast(p, g, b, x, y, 1.);
        lines(p, x, y + 34., 18., MILK, &wrap(t, 20));
    };
    row(p, &d.grown.iter().map(|(_, b)| (*b, format!("{} {}", b.name(), b.kind()))).collect::<Vec<_>>(), 330.);
    row(p, &d.born.iter().map(|b| (b.cub, format!("{}, of {}", b.cub.kind(), b.mother.name()))).collect::<Vec<_>>(), 610.);
    p.button(800., 830., 260., 70., "Go on", Cmd::Next, true);
}
