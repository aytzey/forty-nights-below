//! What a beast wears besides its painted sheet: the parts of what it has learned, and the crown.
use super::*;

/// Joints of a skeleton (limb.rs).
const HIP: usize = 0;
const CHEST: usize = 1;
const NECK: usize = 2;
const NOSE: usize = 3;
const TAIL: usize = 5;

/// Where a part sits: between which two joints and how far, then forward and up from there, its size (all in lengths of a trunk),
/// how far it is turned, and whether the body hides its root.
type Pin = (usize, usize, f32, f32, f32, f32, f32, bool);
fn pin(b: Body, g: Gift) -> Pin {
    match (b, g) {
        // A moth hangs in the air: its tail hangs too, and its mane has to show between the wings.
        (Body::Moth, Gift::Swift) => (HIP, CHEST, 0., -0.5, -0.5, 1.7, -0.6, true),
        (Body::Moth, Gift::Ember) => (CHEST, NECK, 0.4, -0.75, 0.62, 2.4, 0.1, true),
        (_, Gift::Swift) => (TAIL, HIP, 0., -0.42, 0.3, 1.6, 0., true),
        (_, Gift::Shell) => (HIP, CHEST, 0.5, 0., 0.36, 1.75, 0., false),
        (_, Gift::Wings) => (HIP, CHEST, 0.7, -0.5, 0.95, 2.1, 0.3, false),
        (_, Gift::Tusks) => (NOSE, NECK, 0.3, 0.12, -0.05, 1., 0., false),
        (_, Gift::Venom) => (CHEST, NECK, 0.2, -0.2, 0.22, 1.2, 0., false),
        (_, Gift::Ember) => (CHEST, NECK, 0.4, -0.62, 0.62, 2.2, 0.1, true),
    }
}
/// Length of a trunk, as a part of the cell.
fn trunk(b: Body) -> f32 {
    [0.283, 0.313, 0.234, 0.342, 0.303, 0.313, 0.41][b as usize]
}
/// What it has learned that its painted sheet does not show. The White Hart stays white: its page and its card tell.
fn hidden(sheet: &str, h: &Hunter) -> impl Iterator<Item = Gift> {
    let sheet = sheet.to_string();
    h.gifts().skip(1).filter(|_| h.body != Body::Hart).filter(move |&g| !sheet.ends_with(gift_icon(g)))
}
fn hang(p: &Canvas, f: &Puppet, b: Body, g: Gift) -> Option<(Puppet, bool)> {
    let (from, to, share, along, up, size, turn, behind) = pin(b, g);
    let [hip, chest, from, to] = p.joints(f, [HIP, CHEST, from, to])?;
    let (side, l) = (if f.face < 0. { -1. } else { 1. }, trunk(b) * f.h);
    // Everything is worked out for somebody who looks right, then mirrored.
    let way = if b == Body::Moth { Vec2::X } else { ((chest - hip) * vec2(side, 1.)).normalize_or(Vec2::X) };
    let at = from.lerp(to, share) + (way * along + vec2(way.y, -way.x) * up) * l * vec2(side, 1.);
    // Wings beat, tails swing, flames flicker.
    let live = match g { Gift::Wings => 0.06 * (f.t * 6.5).sin(), Gift::Swift => 0.08 * (f.t * 1.9).sin(), Gift::Ember => 0.05 * (f.t * 5.3).sin(), _ => 0. } * (f.t != 0.) as i32 as f32;
    Some((Puppet { sheet: "ui/parts".into(), now: g as u32, was: g as u32, mix: 1., x: at.x, y: at.y, h: size * l, lean: side * (way.to_angle() + turn + live), squash: 1., sway: 0., breath: 0., feet: Vec2::ZERO, drag: Vec2::ZERO, ..f.clone() }, behind))
}
/// The picture of one thing it has learned, where that sits on its body.
pub fn part_of(p: &Canvas, f: &Puppet, b: Body, g: Gift) -> Option<Puppet> { hang(p, f, b, g).map(|x| x.0) }
/// Draws a beast with everything it has learned on its body. `f` is the figure `wear` gives for `h`; the same everywhere, on the board and off it.
pub fn dressed(p: &mut Canvas, f: &Puppet, h: &Hunter, crowned: bool) {
    let parts: Vec<_> = hidden(&f.sheet, h).filter_map(|g| hang(p, f, h.body, g)).collect();
    for x in parts.iter().filter(|x| x.1) { p.puppet(&x.0) }
    p.puppet(f);
    for x in parts.iter().filter(|x| !x.1) { p.puppet(&x.0) }
    // The Hart wears its lessons in its antlers, small as fruit, and they turn with its head.
    if h.body == Body::Hart && let Some([neck, nose]) = p.joints(f, [NECK, NOSE]) {
        let (side, lessons) = (if f.face < 0. { -1. } else { 1. }, h.gifts().skip(1).collect::<Vec<_>>());
        let brow = ((nose - neck) * vec2(side, 1.)).normalize_or(Vec2::X);
        for (i, at) in [(-0.3, 0.2), (-0.36, 0.05), (-0.26, -0.07), (-0.14, -0.13), (-0.01, -0.17), (0.09, -0.13)].into_iter().enumerate() {
            let Some(&g) = lessons.get(i * lessons.len() / 6) else { break };
            let q = neck + brow.rotate(vec2(at.0, at.1)) * vec2(side, 1.) * f.h * 0.92;
            sign(p, g, q.x, q.y + (f.t * 1.6 + i as f32).sin() * 1.5, f.h * 0.1, f.fade);
        }
    }
    // The Hart has a crown of its own.
    if crowned && h.body != Body::Hart && let Some([neck, nose]) = p.joints(f, [NECK, NOSE]) {
        // How far from neck to nose the brow is, and how high over that line.
        let (share, up) = [(0.38, 0.165), (0.25, 0.16), (0.05, 0.215), (0.12, 0.155), (0.3, 0.17), (0.4, 0.125), (0., 0.)][h.body as usize];
        let (w, at) = (f.h * 0.25, neck.lerp(nose, share) - vec2(0., f.h * up));
        let left = seen(&p.holes, p.place(at.x, at.y));
        p.stamp("props/crown", None, at.x, at.y, w, w * 0.67, 0., WHITE, f.fade * left);
    }
}
#[test]
fn only_what_the_sheet_does_not_show_hangs_on_a_body() {
    let mut h = Hunter::new(1, Body::Boar, Some(Gift::Shell));
    h.second = Some(Gift::Wings);
    assert_eq!(hidden("units/boar-shell", &h).collect::<Vec<_>>(), [Gift::Wings]);
    assert_eq!(hidden("units/boar-2-mina", &h).collect::<Vec<_>>(), [Gift::Shell, Gift::Wings]);
}
