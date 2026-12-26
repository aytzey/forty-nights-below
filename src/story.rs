//! Three pictures before the first expedition: who you are, why somebody has to go down, and who waits there.
use crate::{game::*, kit::*, paint::*};

pub const STORY: [(&str, &str); 3] = [
    ("story-1", "Our village stands on the antlers of the White Hart. It sleeps through every winter, and so do we."),
    ("story-3", "This winter it sinks a little every night. Forty more like that, and the dark is at our doors."),
    ("story-4", "The wood below pulls it down, and one beast leads the wood. We call it the Elder. So we send three."),
];
/// Big soft flakes and small sharp ones.
fn snow(p: &mut Canvas, t: f32) {
    if plain() { return }
    for i in 0..44 {
        let (u, v) = ((i as f32 * 0.6180).fract(), (i as f32 * 0.4142).fract());
        let near = i % 6 == 0;
        let k = (t * (0.05 + 0.05 * v) * if near { 1.8 } else { 1. } + v).fract();
        let x = u * 1900. - 200. + k * 220. + (t * (0.5 + u) + v * 9.).sin() * 30.;
        p.glow(x, -40. + k * 980., if near { 34. } else { 5. + 4. * v }, 0xe8f0ff, if near { 0.3 } else { 0.85 });
    }
}
pub fn draw(p: &mut Canvas, g: &Game, i: usize) {
    let (picture, text) = STORY[i];
    // The eye moves slowly into the painting.
    p.lens = (vec2(800., 340.), 1. + 0.05 * ease((g.t / 14.).min(1.)));
    p.backdrop(&format!("fields/{picture}"), 40., WHITE);
    p.lens.1 = 1.;
    if i != 1 { snow(p, g.now) }
    p.foot(730., 460., 0.75);
    p.hit(800., 450., 5000., 3000., Cmd::Next);
    // A sentence a line.
    for (k, l) in text.split_inclusive(". ").enumerate() { p.whisper(800., 712. + k as f32 * 44., 30., BONE, span(g.t, 0.5 + 1.1 * k as f32, 0.7), l.trim()) }
    for k in 0..STORY.len() { p.glyph(Icon::Dot, 800. + (k as f32 - 1.) * 22., 858., 9., 9., if k == i { GOLD } else { 0x5b6871 }, 1.) }
    if i + 1 < STORY.len() { p.button(110., 850., 140., 52., "Skip", Cmd::Skip, false); }
    p.button(1490., 850., 140., 52., "Go on", Cmd::Next, true);
}
