//! Immediate-mode painter: a page lists what it wants on screen every frame, pooled entities follow.
//! Everything uses a 1600 x 900 page with y pointing down.
use crate::{game::Cmd, kit::*, letters::{self, Letters}, limb, field::{HEX, deep, far, near}};
use std::{collections::HashMap, sync::{Arc, Mutex, mpsc}};

pub const GOLD: u32 = 0xe9c98c;
pub const CORAL: u32 = 0xe8705a;
pub const BONE: u32 = 0xfff2dc;
pub const TEAL: u32 = 0x9ccfc4;
pub const MILK: u32 = 0xdcd6c8;
pub const GRAY: u32 = 0xaeb0a8;
pub const FAINT: u32 = 0x7d7f78;
pub const INK: u32 = 0x0e0f0e;
/// Thin lines round panels, pictures and buttons.
pub const RIM: u32 = 0x6b675c;
pub const WHITE: u32 = 0xffffff;

/// Colours are written as everybody writes them and mixed as light mixes.
pub fn ink(c: u32, a: f32) -> [f32; 4] {
    let ch = |s: u32| {
        let v = (c >> s & 255) as f32 / 255.;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    [ch(16), ch(8), ch(0), a]
}
pub fn blend(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((x + (y - x) * k.clamp(0., 1.)) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}
/// 0 to 1 with soft ends.
pub fn ease(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
/// How far `t` is through a span that starts at `from`, eased.
pub fn span(t: f32, from: f32, len: f32) -> f32 {
    ease((t - from) / len)
}

/// White glyphs of the damga atlas, by cell.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Shield = 2,
    Sound = 17,
    Mute = 18,
    Cross = 20,
    Menu = 23,
    Check = 26,
    Up = 47,
    Skull = 36,
    Claw = 37,
    Sleep = 50,
    Dot = 56,
    Halo = 57,
    ShadeTop = 59,
    ShadeLeft = 60,
    ShadeBottom = 61,
    ShadeRight = 62,
}

/// A painting on its way to the screen, with smaller copies of itself behind it.
pub struct Painting {
    pub id: u32,
    pub w: u32,
    pub h: u32,
    pub copies: u32,
    pub bytes: Vec<u8>,
}
struct Entry {
    size: Vec2,
    name: String,
    /// The shape under the paint (tools/relief.py), 0 for none.
    relief: u32,
}
pub struct Art {
    ids: HashMap<String, u32>,
    all: Vec<Entry>,
    /// Paintings to read, and those that have been.
    ask: mpsc::Sender<(u32, std::path::PathBuf)>,
    pub ready: mpsc::Receiver<Painting>,
    /// Paintings nobody needs any more.
    pub gone: Vec<u32>,
    /// Drawn here and not read from the disk.
    pub made: Vec<Painting>,
    pub letters: Letters,
    /// Unit sheets that exist on disk, and how many times as wide as high they are.
    sheets: HashMap<String, f32>,
    rigs: HashMap<String, limb::Rig>,
    /// The square of a figure without bones.
    card: limb::Skin,
    /// For the tests: paintings that were asked for and are not there.
    pub lost: Vec<String>,
    /// The engine's own scene, for whoever has an engine. Without it everything is painted.
    pub solid: Option<crate::solid::Set>,
}
impl Art {
    pub fn get(&mut self, name: &str) -> u32 {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let path = crate::assets().join(format!("{name}.png"));
        if cfg!(test) && !path.exists() { self.lost.push(name.into()) }
        let id = self.enter(name, sized(&path).unwrap_or(Vec2::ONE));
        let _ = self.ask.send((id, path));
        let shape = format!("relief/{name}");
        // The other looks of a person are painted over the first one and have its shape.
        let first = name.strip_suffix("-b").or(name.strip_suffix("-c")).unwrap_or(name);
        let path = crate::assets().join(format!("relief/{first}.png"));
        if !plain() && path.exists() {
            let relief = self.enter(&shape, Vec2::ONE);
            self.all[id as usize].relief = relief;
            let _ = self.ask.send((relief, path));
        }
        id
    }
    fn enter(&mut self, name: &str, size: Vec2) -> u32 {
        let id = self.all.len() as u32;
        self.all.push(Entry { size, name: name.into(), relief: 0 });
        self.ids.insert(name.into(), id);
        id
    }
    /// Somebody still wants it. A sheet can be let go of while it is being read.
    pub fn wanted(&self, id: u32) -> bool {
        self.ids.get(&self.all[id as usize].name) == Some(&id)
    }
    /// How many paintings anybody has asked for. The next one gets this number.
    pub fn count(&self) -> u32 {
        self.all.len() as u32
    }
    pub fn name(&self, id: u32) -> &str {
        &self.all[id as usize].name
    }
    /// How large a painting is, in its own pixels.
    pub fn size(&mut self, name: &str) -> Vec2 {
        let id = self.get(name);
        self.all[id as usize].size
    }
    pub fn sheet(&self, name: &str) -> bool {
        self.sheets.contains_key(name)
    }
    /// Unit sheets grow: how many poses one has follows from its size.
    fn cut(&self, sheet: &str) -> (f32, f32, f32) {
        let (count, aspect, feet) = cut(sheet);
        (self.sheets.get(sheet).map_or(count, |w| (w / aspect).round().max(1.)), aspect, feet)
    }
    /// Lets go of unit sheets that nobody on the page wears any more.
    pub fn keep(&mut self, worn: &[String]) {
        let gone = &mut self.gone;
        self.ids.retain(|k, id| {
            let sheet = k.strip_prefix("relief/").unwrap_or(k);
            let stays = !sheet.starts_with("units/") || worn.iter().any(|w| w == sheet);
            if !stays { gone.push(*id) }
            stays
        });
    }
    /// The sheet the words of page `i` stand on.
    fn words(&mut self, i: usize) -> u32 {
        let name = format!("gen/words{i}");
        if let Some(&id) = self.ids.get(&name) {
            return id;
        }
        let id = self.enter(&name, Vec2::splat(letters::SHEET as f32));
        self.made.push(Painting { id, w: letters::SHEET as u32, h: letters::SHEET as u32, copies: 1, bytes: [255, 255, 255, 0].repeat(letters::SHEET * letters::SHEET) });
        id
    }
}
/// The first bytes of a PNG hold its size.
fn sized(path: &std::path::Path) -> Option<Vec2> {
    let mut head = [0; 24];
    std::io::Read::read_exact(&mut std::fs::File::open(path).ok()?, &mut head).ok()?;
    let size = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap()) as f32;
    Some(vec2(size(16), size(20)))
}

/// What the engine draws, in this order: squares, bodies, their shadows, and the light on everything before it.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum Layer {
    Picture,
    Figure,
    Shadow,
    Light,
    /// A picture whose blue parts are wet and move.
    Water,
    /// Mist over the ground. Its colour says what light it hangs in.
    Air,
    /// A painting that knows how near everything in it is: what is near slides over what is far.
    Deep,
    /// A picture from the studio (solid.rs). It has no image of its own.
    Cast,
}
/// NIGHTS_PLAIN: only what the reference painter (examples/snap.rs) knows too, for comparing the two.
pub fn plain() -> bool {
    static PLAIN: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("NIGHTS_PLAIN").is_some());
    *PLAIN
}
/// NIGHTS_BARE: a fight's page shows the empty place and nothing else, to take its picture for the doors (assets/maps).
pub fn bare() -> bool {
    static BARE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("NIGHTS_BARE").is_some());
    *BARE
}
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Corner {
    /// On the page.
    pub at: [f32; 2],
    pub uv: [f32; 2],
    /// Linear light. The lamp sheet multiplies by it, up to twice.
    pub col: [f32; 4],
    /// How large things are where it is, if it is part of the scene, and 0 if it lies on the page.
    pub far: f32,
}
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Piece {
    pub kind: Layer,
    pub image: u32,
    /// Its share of the faces, three corners each, and its first corner. The next piece begins where its own end.
    pub first: u32,
    pub count: u32,
    pub corner: u32,
    /// The painting's relief, 0 for none.
    pub relief: u32,
    pub coat: Coat,
}
/// What a figure wears over its paint.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[repr(C)]
pub struct Coat {
    /// Pose, last pose, mix, poses on the sheet (negative: mirrored).
    pub frame: [f32; 4],
    pub flash: [f32; 4],
    pub glow: [f32; 4],
    /// Sway, breath, grey, burn. A shadow: where the feet are.
    pub warp: [f32; 4],
    /// Which way the light comes from (y grows down), how much of it falls through leaves, and a place for the engine.
    pub lamp: [f32; 4],
    /// Its colour, the brightest part of it 1.
    pub hue: [f32; 4],
}
#[derive(Default)]
pub struct Sheet {
    pub corners: Vec<Corner>,
    pub faces: Vec<u32>,
    pub pieces: Vec<Piece>,
}
impl Sheet {
    fn piece(&mut self, kind: Layer, image: u32, relief: u32, coat: Coat, deep: bool) -> &mut Piece {
        // Neighbours from the same painting go to the screen together.
        let joins = matches!(kind, Layer::Picture | Layer::Water | Layer::Air) && self.pieces.last().is_some_and(|p| p.kind == kind && p.image == image && self.corners.get(p.corner as usize).is_none_or(|c| (c.far > 0.) == deep));
        if !joins {
            self.pieces.push(Piece { kind, image, first: self.faces.len() as u32, count: 0, corner: self.corners.len() as u32, relief, coat });
        }
        self.pieces.last_mut().unwrap()
    }
    fn square(&mut self, kind: Layer, image: u32, at: [(Vec2, f32); 4], uv: Rect, col: [f32; 4]) {
        let n = self.corners.len() as u32;
        self.piece(kind, image, 0, default(), at[0].1 > 0.).count += 6;
        self.faces.extend([n, n + 1, n + 2, n + 1, n + 3, n + 2]);
        let uv = [[uv.min.x, uv.min.y], [uv.max.x, uv.min.y], [uv.min.x, uv.max.y], [uv.max.x, uv.max.y]];
        self.corners.extend(at.iter().zip(uv).map(|(p, uv)| Corner { at: p.0.to_array(), uv, col, far: p.1 }));
    }
}

/// What is drawn of a body.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shown {
    All,
    /// The head and the neck, for whoever has two.
    Head,
    /// All but the shins and the boots, for whoever has other ones.
    Bare,
}
/// A painted figure cut from a pose sheet.
#[derive(Clone, PartialEq, Debug)]
pub struct Puppet {
    pub sheet: String,
    pub now: u32,
    pub was: u32,
    /// 0 shows the old pose, 1 the new one.
    pub mix: f32,
    /// Feet.
    pub x: f32,
    pub y: f32,
    /// Height of the whole cell.
    pub h: f32,
    /// -1 looks left, 1 looks right; the values between turn the paper.
    pub face: f32,
    pub squash: f32,
    pub lean: f32,
    pub sway: f32,
    pub breath: f32,
    pub tint: u32,
    pub fade: f32,
    pub flash: (u32, f32),
    pub glow: (u32, f32),
    pub grey: f32,
    /// 0 whole, 1 burnt away.
    pub burn: f32,
    pub light: Vec3,
    /// Where that light comes from. All zero is light from everywhere, as in a book.
    pub lamp: Lamp,
    /// Its own clock. At 0 nothing moves by itself.
    pub t: f32,
    /// How far it lifts its head to look at something, in radians.
    pub look: f32,
    /// Which way everything loose trails, in pixels of the page.
    pub drag: Vec2,
    /// How far the body has moved off its feet.
    pub feet: Vec2,
    /// How much thicker the trunk is than its painting.
    pub fat: f32,
    pub show: Shown,
    /// How many hexes it has walked, if it walks.
    pub gait: Option<f32>,
}
impl Default for Puppet {
    fn default() -> Self {
        Self {
            sheet: String::new(), now: 0, was: 0, mix: 1., x: 0., y: 0., h: 150., face: 1., squash: 1., lean: 0., sway: 0., breath: 0.,
            tint: WHITE, fade: 1., flash: (WHITE, 0.), glow: (WHITE, 0.), grey: 0., burn: 0., light: Vec3::ONE, lamp: Lamp::default(),
            t: 0., look: 0., drag: Vec2::ZERO, feet: Vec2::ZERO, fat: 0., show: Shown::All, gait: None,
        }
    }
}
/// A sheet of one of the three people, whatever they look like.
pub fn human(sheet: &str) -> bool {
    ["units/lal", "units/boran", "units/saye"].iter().any(|n| sheet.starts_with(n))
}
/// Poses on a sheet, cell width over height, and where the feet stand in the cell.
fn cut(sheet: &str) -> (f32, f32, f32) {
    match sheet {
        s if human(s) => (12., 560. / 512., 0.961),
        "units/hart" => (7., 1., 0.98),
        // Trees and flames bend in the wind like everybody else.
        "props/flame" => (1., 116. / 50., 0.96),
        // What a second trait looks like, held by its middle: swift, shell, wings, tusks, venom, ember.
        "ui/parts" => (6., 1., 0.5),
        "parts/wild" => (8., 1., 0.5),
        s if s.starts_with("parts/head") => (1., 1., 0.5),
        s if s.starts_with("parts/") => (6., 1., 0.5),
        s if s.ends_with("-figure") => (6., 560. / 512., 0.961),
        s if s.ends_with("-tree") => (1., 1. / 1.18, 0.96),
        _ => (7., 1.25, 0.961),
    }
}
/// A card is a little larger than the cell so that sway and glow have room.
const CARD_GRID: Vec4 = vec4(1.12, 1.12, -0.06, -0.06);
/// How much of a body is left here.
pub fn seen(holes: &[(Vec2, Vec2, f32)], at: Vec2) -> f32 {
    holes.iter().map(|h| h.2.lerp(1., span(((at - h.0) / h.1).length(), 0.7, 0.5))).fold(1., f32::min)
}
/// Takes from a shape what lies beyond a line; `out` says how far beyond it a corner is. `was` only saves memory.
fn clip(cut: &mut Vec<Corner>, was: &mut Vec<Corner>, out: impl Fn(&Corner) -> f32) {
    std::mem::swap(cut, was);
    cut.clear();
    for (i, a) in was.iter().enumerate() {
        let b = &was[(i + 1) % was.len()];
        let (da, db) = (out(a), out(b));
        if da <= 0. { cut.push(*a) }
        if (da <= 0.) != (db <= 0.) {
            let t = da / (da - db);
            let mix = |x: f32, y: f32| x + (y - x) * t;
            cut.push(Corner { at: [0, 1].map(|i| mix(a.at[i], b.at[i])), uv: [0, 1].map(|i| mix(a.uv[i], b.uv[i])), col: [0, 1, 2, 3].map(|i| mix(a.col[i], b.col[i])), far: mix(a.far, b.far) });
        }
    }
}
/// A figure on its way to the page: its coat, its bones, and where the middle of its cell lies.
struct Body {
    coat: Coat,
    tint: [f32; 4],
    /// Size of a mesh square and its first corner, in parts of the cell.
    grid: Vec4,
    /// The cell in the pixels of the bones, and where the feet are.
    size: Vec3,
    /// Where a shadow falls for every height above the feet, in cells.
    fall: Vec2,
    bones: limb::Bones,
    /// The painted pose whose skin this is. A stiff card has none.
    pose: Option<u32>,
    show: Shown,
    at: Vec2,
    angle: f32,
    scale: Vec2,
}
/// Lays a skeleton into a figure that has one.
fn bend(art: &Art, p: &Puppet, b: &mut Body) {
    let Some(rig) = art.rigs.get(&p.sheet).filter(|r| r.poses() as f32 == b.coat.frame[3].abs()) else { return };
    let (shown, bones) = rig.stand(p, if p.face < 0. { -1. } else { 1. });
    (b.coat.frame[0], b.coat.frame[1], b.coat.frame[2], b.bones) = (shown as f32, shown as f32, 1., bones);
    (b.coat.warp[0], b.coat.warp[1]) = (0., 0.);
    (b.size.x, b.size.y) = (rig.wide, limb::CELL);
    b.grid = vec4(limb::STEP / rig.wide, limb::STEP / limb::CELL, 0., 0.);
    b.pose = Some(shown);
    b.show = p.show;
}

/// The hour and every lamp of a valley: place, reach, strength, colour.
#[derive(Clone, Default)]
pub struct Light {
    pub room: Vec3,
    pub sun: f32,
    pub lamps: Vec<(Vec2, f32, f32, u32)>,
    /// What falls through the leaves, sun or moon: its colour, and how much of it.
    pub beam: Vec3,
    pub shine: f32,
    /// Above this line is scenery that no lamp reaches.
    pub sky: f32,
    /// How far dark paint sinks and light paint comes forward.
    pub grade: f32,
}
impl Light {
    /// What falls on somebody who stands here, never darker than `least`.
    pub fn at(&self, p: Vec2, least: f32) -> Vec3 {
        let sun = ((p.x - 300.) / 1500. + (500. - p.y) / 1400.).clamp(0., 1.) * self.sun;
        let c = self.lamps.iter().fold(self.room * (0.8 + 0.62 * sun), |c, l| {
            c + hue(l.3) * l.2 * (1. - ((p - l.0) * vec2(1., 1.6)).length() / l.1).max(0.).powf(1.7)
        });
        let top = c.max_element().max(0.001);
        let full = top.clamp(least, 1.12);
        c / top * full * 0.55 + Vec3::splat(full * 0.45)
    }
}
/// The one direction that all the light on somebody adds up to.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Lamp {
    /// Towards the light on the page, as long as its share of all the light, 0 to 1.
    pub from: Vec2,
    /// How much of the day is left to fall through the leaves.
    pub sun: f32,
    pub hue: Vec3,
}
impl Light {
    /// Where the light comes from for somebody who stands at `p`.
    pub fn lamp(&self, p: Vec2) -> Lamp {
        if plain() { return Lamp::default() }
        let sun = ((p.x - 300.) / 1500. + (500. - p.y) / 1400.).clamp(0., 1.) * self.sun;
        let day = self.room * 0.62 * (0.35 + sun);
        let (mut from, mut hues, mut all) = (vec2(0.76, -0.65) * day.max_element(), day, (self.room * 0.8).max_element() + day.max_element());
        for l in &self.lamps {
            let way = l.0 - p;
            let c = hue(l.3) * l.2 * (1. - (way * vec2(1., 1.6)).length() / l.1).max(0.).powf(1.2);
            // Whoever stands in a lamp is lit from the front.
            from += way / (way.length() + 45.) * c.max_element();
            hues += c * way.length() / (way.length() + 45.);
            all += c.max_element();
        }
        Lamp { from: (from / all.max(0.001)).clamp_length_max(1.), sun: self.shine, hue: hues / hues.max_element().max(0.001) }
    }
}
fn hue(c: u32) -> Vec3 {
    let [r, g, b, _] = ink(c, 1.);
    vec3(r, g, b)
}

/// How what is painted next lies in the valley. Places are those of the flat board.
#[derive(Clone, Copy, PartialEq)]
pub enum Lie {
    /// Flat on the page, no valley.
    Page,
    /// On the ground: every corner recedes by itself.
    Ground,
    /// Upright. Its foot is here, and all of it is as large as things are here.
    Foot(Vec2),
}

pub struct Canvas<'a> {
    pub art: &'a mut Art,
    pub sheet: Sheet,
    pub mouse: Vec2,
    /// It lies where the page before has left it: nothing opens under it by itself.
    pub still: bool,
    pub hot: Option<Cmd>,
    /// Everything on this page that can be clicked, what lies on top last.
    pub spots: Vec<(Rect, Cmd)>,
    /// The golden buttons. If there is one, Enter and Space press it.
    pub gold: Vec<Cmd>,
    /// The hex of the board under the mouse, whoever's turn it is.
    pub over: Option<nights_rules::Hex>,
    /// For the tests: every word on the page, and every card and button with the number of words before it.
    pub words: Vec<(Rect, String)>,
    pub cards: Vec<(usize, Rect)>,
    pub tip: Option<(String, String)>,
    /// From where to where on the page the tip must leave clear what it is about.
    pub clear: Option<(f32, f32)>,
    /// What the right button does here.
    pub alt: Option<Cmd>,
    /// Moves everything that follows: screen shake, sliding cards.
    pub off: Vec2,
    /// A point that stays where it is while everything around it grows.
    pub lens: (Vec2, f32),
    pub lie: Lie,
    /// How much of the plane the window shows, 1600 x 900 or more, and window pixels to one of ours.
    pub view: Vec2,
    dots: f32,
    /// Which way the eye leans, in pixels of the page.
    pub lean: Vec2,
    pub now: f32,
    /// The light that everybody stands in who brings none of its own.
    pub hour: Option<Light>,
    /// Windows in every body drawn from now on: the middle on the page, how far each way, how much of the body stays.
    pub holes: Vec<(Vec2, Vec2, f32)>,
    /// The painting under the light, its corner on the page and one over its size.
    under: (u32, [f32; 4]),
}
impl<'a> Canvas<'a> {
    pub fn new(art: &'a mut Art, mouse: Vec2, view: Vec2, dots: f32) -> Self {
        Self { view, dots, art, mouse, still: false, hot: None, spots: vec![], gold: vec![], over: None, words: vec![], cards: vec![], tip: None, clear: None, alt: None, off: Vec2::ZERO, lens: (Vec2::ZERO, 1.), lie: Lie::Page, lean: Vec2::ZERO, now: 0., hour: None, holes: vec![], under: default(), sheet: default() }
    }
    pub fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        (self.mouse.x - x).abs() <= w * 0.5 && (self.mouse.y - y).abs() <= h * 0.5
    }
    pub fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, cmd: Cmd) -> bool {
        let over = self.inside(x, y, w, h);
        self.spots.push((Rect::from_center_size(vec2(x, y), vec2(w, h)), cmd));
        if over {
            self.hot = Some(cmd)
        }
        over
    }
    /// Forgets everything under a dialog.
    pub fn cover(&mut self, a: f32) {
        self.hot = None;
        self.spots.clear();
        self.gold.clear();
        self.words.clear();
        self.cards.clear();
        self.over = None;
        self.tip = None;
        self.alt = None;
        self.rect(800., 450., 5000., 3000., INK, a);
    }
    pub fn place(&self, x: f32, y: f32) -> Vec2 {
        let v = match self.lie {
            Lie::Page => vec2(x, y),
            Lie::Ground => far(vec2(x, y)).0,
            Lie::Foot(f) => { let (at, k) = far(f); at + (vec2(x, y) - f) * k }
        };
        let (eye, k) = self.lens;
        eye + (v - eye) * k + self.off
    }
    /// How large things are at `y` for the engine's scene, 0 on a flat page.
    fn depth(&self, y: f32) -> f32 {
        if !self.art.solid.as_ref().is_some_and(|s| s.on) { return 0. }
        match self.lie { Lie::Page => 0., Lie::Ground => deep(y), Lie::Foot(f) => deep(f.y) }
    }
    /// How large things are at `y`.
    fn size(&self, y: f32) -> f32 {
        self.lens.1 * match self.lie { Lie::Page => 1., Lie::Ground => deep(y), Lie::Foot(f) => far(f).1 }
    }
    #[expect(clippy::too_many_arguments)]
    fn paint(&mut self, image: u32, uv: Rect, x: f32, y: f32, w: f32, h: f32, angle: f32, col: [f32; 4]) {
        self.paint_as(Layer::Picture, image, uv, x, y, w, h, angle, col);
    }
    #[expect(clippy::too_many_arguments)]
    fn paint_as(&mut self, kind: Layer, image: u32, uv: Rect, x: f32, y: f32, w: f32, h: f32, angle: f32, col: [f32; 4]) {
        let (half, turn) = (vec2(w, h) * 0.5, Vec2::from_angle(angle));
        let at = [vec2(-1., -1.), vec2(1., -1.), vec2(-1., 1.), vec2(1., 1.)].map(|q| { let v = vec2(x, y) + turn.rotate(q * half); (self.place(v.x, v.y), self.depth(v.y)) });
        self.sheet.square(kind, image, at, uv, col);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        if w > 0. && h > 0. && a > 0. {
            let white = self.art.get("gen/white");
            self.paint(white, WHOLE, x, y, w, h, 0., ink(c, a));
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: u32, alpha: f32) {
        let mid = (a + b) * 0.5;
        let white = self.art.get("gen/white");
        self.paint(white, WHOLE, mid.x, mid.y, a.distance(b) + w * 0.5, w, (b - a).to_angle(), ink(c, alpha))
    }
    /// The same with soft edges, for whatever hangs in the air.
    pub fn strand(&mut self, a: Vec2, b: Vec2, w: f32, c: u32, alpha: f32) {
        let mid = (a + b) * 0.5;
        self.stamp("gen/strand", None, mid.x, mid.y, a.distance(b) + 0.6, w, (b - a).to_angle(), c, alpha);
    }
    #[expect(clippy::too_many_arguments)]
    pub fn stamp(&mut self, name: &str, cut: Option<Rect>, x: f32, y: f32, w: f32, h: f32, angle: f32, c: u32, a: f32) {
        if a <= 0. || w <= 0. || h <= 0. {
            return;
        }
        let image = self.art.get(name);
        let size = self.art.all[image as usize].size;
        let uv = cut.map_or(WHOLE, |r| Rect { min: r.min / size, max: r.max / size });
        let wet = name.ends_with("-pool") && !plain();
        self.paint_as(if wet { Layer::Water } else { Layer::Picture }, image, uv, x, y, w, h, angle, ink(c, a));
    }
    /// Mist that drifts over everything painted so far, and the shafts of light in it.
    pub fn mist(&mut self, l: &Light, a: f32) {
        if plain() { return }
        let white = self.art.get("gen/white");
        let c = (l.room * vec3(0.13, 0.23, 0.26)).min(Vec3::ONE);
        let coat = Coat { lamp: [0., 0., l.shine, 0.], hue: l.beam.extend(0.).to_array(), ..default() };
        self.sheet.piece(Layer::Air, white, 0, coat, self.depth(450.) > 0.);
        self.paint_as(Layer::Air, white, WHOLE, 800., 450., self.view.x + 60., self.view.y + 60., 0., c.extend(a).to_array());
    }
    /// A spark, brighter than the page.
    pub fn spark(&mut self, x: f32, y: f32, size: f32, a: f32) {
        let glow = self.art.get("gen/glow");
        self.paint(glow, WHOLE, x, y, size, size, 0., [3.2, 1.2, 0.28, a]);
    }
    /// Paint that gives light, stretched along `v`. Pale colours shine, dull ones are dust.
    #[expect(clippy::too_many_arguments)]
    pub fn shine(&mut self, name: &str, at: Vec2, w: f32, h: f32, angle: f32, c: u32, a: f32) {
        let image = self.art.get(name);
        let [r, g, b, a] = ink(c, a);
        let k = if r.max(g).max(b) > 0.8 && !plain() { 2.2 } else { 1. };
        self.paint(image, WHOLE, at.x, at.y, w, h, angle, [r * k, g * k, b * k, a]);
    }
    /// Embers that rise from a fire.
    pub fn embers(&mut self, at: Vec2, n: usize, t: f32) {
        if plain() { return }
        for i in 0..n {
            let a = i as f32 * 0.618 + at.x * 0.013;
            let k = (t * (0.32 + 0.16 * (a * 7.).fract()) + a).fract();
            let x = at.x + ((a * 13.).fract() - 0.5) * 44. + (t * 1.7 + a * 9.).sin() * 16. * k + 26. * k * k;
            self.spark(x, at.y - 150. * k, 13. * (1. - 0.6 * k), (k * 8.).min(1.) * (1. - k));
        }
    }
    /// What falls on somebody at `at` and from where, on a page with an hour of its own.
    pub fn falls(&self, at: Vec2) -> Option<(Vec3, Lamp)> {
        self.hour.as_ref().map(|l| (l.at(at, 0.8), l.lamp(at)))
    }
    /// How far something `near` the eye slides when the cursor moves, 0 to 1.
    pub fn slide(&self, near: f32) -> Vec2 {
        self.lean * near
    }
    pub fn pic(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        self.stamp(name, None, x, y, w, h, 0., c, a);
    }
    pub fn glyph(&mut self, i: Icon, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        let i = i as usize;
        let corner = vec2((i % 8) as f32 * 128., (i / 8) as f32 * 128.);
        self.stamp("art/damga", Some(Rect::from_corners(corner + 1.5, corner + 126.5)), x, y, w, h, 0., c, a);
    }
    /// One piece of the effect sheet.
    #[expect(clippy::too_many_arguments)]
    pub fn piece(&mut self, i: u8, x: f32, y: f32, w: f32, h: f32, angle: f32, c: u32, a: f32) {
        let corner = vec2((i % 4) as f32, (i / 4) as f32) * 256.;
        self.stamp("ui/fx", Some(Rect::from_corners(corner + 1.5, corner + 254.5)), x, y, w, h, angle, c, a);
    }
    pub fn arrow(&mut self, x: f32, y: f32, s: f32, angle: f32, c: u32, a: f32) {
        let corner = vec2(128., 384.);
        self.stamp("art/damga", Some(Rect::from_corners(corner + 1.5, corner + 126.5)), x, y, s, s, angle, c, a);
    }
    pub fn glow(&mut self, x: f32, y: f32, size: f32, c: u32, a: f32) {
        self.pic("gen/glow", x, y, size, size, c, a);
    }
    /// A painting that covers the page however wide the window is. `top` of it stays above the edge.
    pub fn backdrop(&mut self, name: &str, top: f32, c: u32) {
        self.rect(800., 450., 5000., 3000., INK, 1.);
        // Wider or taller windows see the same painting, only larger.
        let k = self.wide();
        let w = 1600. + top * 2. + 16.;
        let h = w * 941. / 1672.;
        let y = 450. + (h * 0.5 - top * 1.05 - 454.) * k;
        // How far the near things slide, and what stays where it is because somebody stands on it.
        let (far, still) = match name { "art/below" => (2.2, 0.42), "fields/village" => (1.4, 0.28), n if n.starts_with("kit/") => (0., 0.), _ => (1.2, 0.4) };
        self.deep(name, y, vec2(w, h) * k, c, far, still, 9999.);
        // Every flame in the painting burns: where it is, and how far it shines.
        let flames: &[(f32, f32, f32)] = match name {
            "fields/in-den" => &[(356., 222., 440.), (1364., 196., 360.)],
            "fields/in-market" => &[(398., 190., 440.), (1456., 152., 340.)],
            "fields/in-forge" => &[(110., 420., 700.)],
            _ => return,
        };
        if plain() { return }
        let mut l = Light { room: vec3(1.22, 1.26, 1.38), grade: 0.2, sky: -999., ..default() };
        for (i, &(x, y, r)) in flames.iter().enumerate() {
            let t = self.now + i as f32 * 2.7;
            let flick = 1. + 0.05 * (t * 8.3).sin() + 0.04 * (t * 13.1).sin() + 0.05 * (t * 1.9).sin();
            let at = vec2(800. + (x - 800.) * k, 450. + (y - 450.) * k);
            l.lamps.push((at, r * k * flick, 0.75 * flick, 0xffa84c));
            self.shine("gen/glow", at, r * 0.42 * k * flick, r * 0.42 * k * flick, 0., 0xffb45a, 0.14 * flick);
        }
        self.light(&l);
    }
    /// The page from here to there (0 to 1 from the left) out of another painting of the same view. Its sides melt into what is there already.
    pub fn pane(&mut self, name: &str, from: f32, to: f32, a: f32) {
        const SOFT: f32 = 0.02;
        if a <= 0. { return }
        let (size, k) = (self.art.size(name), self.wide());
        let page = vec2(1616., 1616. * 941. / 1672.) * k;
        let y = 450. + (page.y / k * 0.5 - 454.) * k;
        for (x, end, l, r) in [(from, from + SOFT, 0., a), (from + SOFT, to - SOFT, a, a), (to - SOFT, to, a, 0.)] {
            // At the edge of the page there is nothing to melt into.
            let (l, r) = (if from <= 0. { a } else { l }, if to >= 1. { a } else { r });
            self.stamp(name, Some(Rect { min: vec2(x, 0.) * size, max: vec2(end, 1.) * size }), 800. + ((x + end) * 0.5 - 0.5) * page.x, y, (end - x) * page.x, page.y, 0., WHITE, 1.);
            let n = self.sheet.corners.len();
            for (c, a) in self.sheet.corners[n - 4..].iter_mut().zip([l, r, l, r]) { c.col[3] = a }
        }
    }
    /// A painting with depth. The next light falls on it.
    #[expect(clippy::too_many_arguments)]
    fn deep(&mut self, name: &str, y: f32, size: Vec2, c: u32, far: f32, still: f32, ends: f32) {
        let (image, on) = (self.art.get(name), size * self.lens.1);
        let (relief, from, slide) = (self.art.all[image as usize].relief, self.place(800. - size.x * 0.5, y - size.y * 0.5), self.slide(far));
        self.under = (image, [from.x, from.y, 1. / on.x, 1. / on.y]);
        self.pic(name, 800., y, size.x, size.y, c, 1.);
        if relief == 0 || far == 0. { return }
        self.own(Layer::Deep, relief, Coat { frame: self.under.1, lamp: [slide.x / on.x, slide.y / on.y, still, 0.], warp: [ends, 0., 0., 0.], ..default() });
    }
    /// Leaves and roots close to the eye. The wind goes through their upper half.
    pub fn front(&mut self, name: &str) {
        let near = self.slide(1.);
        self.pic(name, 800. + near.x, 450. + near.y, 1642., 924., WHITE, 1.);
        if !plain() { self.own(Layer::Deep, 0, Coat { warp: [0., 2.4, 0., 0.], ..default() }) }
    }
    /// The last picture gets a coat, so it no longer goes to the screen together with its neighbours.
    fn own(&mut self, kind: Layer, relief: u32, coat: Coat) {
        let mut own = self.sheet.pieces.pop().unwrap();
        if own.count > 6 {
            let rest = Piece { count: own.count - 6, ..own };
            self.sheet.pieces.push(rest);
            (own.first, own.count, own.corner) = (own.first + rest.count, 6, self.sheet.corners.len() as u32 - 4);
        }
        self.sheet.pieces.push(Piece { kind, relief, coat, ..own });
    }
    /// The plate of a valley, as large as the page.
    pub fn ground(&mut self, name: &str) {
        // The ground itself keeps still, or the hexes would leave it.
        self.deep(name, 450., vec2(1616., 909.6), WHITE, 1.6, 0.16, 350.);
    }
    fn wide(&self) -> f32 {
        (self.view.x / 1600.).max(self.view.y / 900.).max(1.)
    }
    /// The bottom of a page goes dark, down to the edge of the tallest window.
    pub fn foot(&mut self, y: f32, h: f32, a: f32) {
        self.glyph(Icon::ShadeBottom, 800., y, 5000., h, INK, a);
        self.rect(800., y + h * 0.5 + 400., 5000., 800., INK, a);
    }
    pub fn vignette(&mut self, a: f32) {
        let k = self.wide();
        for (i, x, y, w, h) in [
            (Icon::ShadeTop, 800., 90., 1620., 200.),
            (Icon::ShadeLeft, 105., 450., 230., 920.),
            (Icon::ShadeRight, 1495., 450., 230., 920.),
            (Icon::ShadeBottom, 800., 790., 1620., 240.),
        ] {
            self.glyph(i, 800. + (x - 800.) * k, 450. + (y - 450.) * k, w * k, h * k, 0x040b13, a);
        }
    }
    /// Nine-slice: `edge` source pixels at each side keep their shape and are drawn `k` wide.
    #[expect(clippy::too_many_arguments)]
    pub fn slice(&mut self, name: &str, size: Vec2, edge: Vec2, k: f32, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        let ky = if edge.y == 0. { 0. } else { k * edge.y / edge.x };
        let xs = [x - w * 0.5, x - w * 0.5 + k, x + w * 0.5 - k, x + w * 0.5];
        let ys = [y - h * 0.5, y - h * 0.5 + ky, y + h * 0.5 - ky, y + h * 0.5];
        let u = [0., edge.x, size.x - edge.x, size.x];
        let v = [0., edge.y, size.y - edge.y, size.y];
        for i in 0..3 {
            for j in 0..3 {
                self.stamp(
                    name,
                    Some(Rect::new(u[i], v[j], u[i + 1], v[j + 1])),
                    (xs[i] + xs[i + 1]) * 0.5,
                    (ys[j] + ys[j + 1]) * 0.5,
                    xs[i + 1] - xs[i],
                    ys[j + 1] - ys[j],
                    0.,
                    c,
                    a,
                );
            }
        }
    }
    /// The light of a valley: it multiplies everything painted before it by 0 to 2.
    pub fn light(&mut self, l: &Light) {
        const STEP: f32 = 25.;
        let half = (self.view * 0.5 / STEP).ceil().max(vec2(32., 18.)) + 1.;
        let (nx, ny) = (half.x as u32 * 2, half.y as u32 * 2);
        // The light finds the stones and the grass of the plate that it falls on.
        let (plate, frame) = self.under;
        let relief = self.art.all[plate as usize].relief;
        self.sheet.piece(Layer::Light, plate, relief, Coat { frame, lamp: [l.sky, if plain() { 0. } else { l.grade }, if plain() { 0. } else { l.shine }, 0.], ..default() }, false).count += nx * ny * 6;
        let lie = std::mem::replace(&mut self.lie, Lie::Page);
        let (n, hues) = (self.sheet.corners.len() as u32, l.lamps.iter().map(|l| hue(l.3) * l.2).collect::<Vec<_>>());
        for j in 0..=ny {
            for i in 0..=nx {
                let page = vec2(800., 450.) + (vec2(i as f32, j as f32) - half) * STEP;
                let at = if lie == Lie::Page { page } else { near(page) };
                let sun = ((at.x - 300.) / 1500. + (500. - at.y) / 1400.).clamp(0., 1.) * l.sun;
                let mut c = l.room * (0.7 + 0.9 * sun);
                for (lamp, hue) in l.lamps.iter().zip(&hues) {
                    let d = ((at - lamp.0) * vec2(1., 1.6)).length() / lamp.1;
                    if d < 1. { c += *hue * (1. - d).powf(1.7) }
                }
                // The scenery above the ground only takes the hour, not the lamps.
                let c = (l.room * 0.5 + 0.35 * l.room.max_element().min(1.)).lerp(c, ((page.y - l.sky) / 80.).clamp(0., 1.)).min(Vec3::splat(2.));
                let p = self.place(page.x, page.y);
                self.sheet.corners.push(Corner { at: p.to_array(), uv: l.lamp(at).from.to_array(), col: c.extend(1.).to_array(), far: 0. });
            }
        }
        for j in 0..ny {
            for i in 0..nx {
                let a = n + j * (nx + 1) + i;
                let c = a + nx + 1;
                self.sheet.faces.extend([a, a + 1, c, a + 1, c + 1, c]);
            }
        }
        self.lie = lie;
    }
    /// The shadow of a cut-out on the ground, away from its lamp. Without one the light is at the upper right.
    #[expect(clippy::too_many_arguments)]
    pub fn cast(&mut self, sheet: &str, poses: f32, pose: u32, flip: bool, feet: f32, x: f32, y: f32, w: f32, h: f32, a: f32, lamp: Lamp) {
        let body = self.lying(poses, pose, flip, feet, x, y, w, h, a, lamp);
        self.lay(Layer::Shadow, sheet, body);
    }
    #[expect(clippy::too_many_arguments)]
    fn lying(&self, poses: f32, pose: u32, flip: bool, feet: f32, x: f32, y: f32, w: f32, h: f32, a: f32, lamp: Lamp) -> Body {
        let frame = [pose as f32, pose as f32, 1., poses * if flip { -1. } else { 1. }];
        let fall = if lamp == Lamp::default() { vec2(-0.62, 0.2) } else {
            // From the front it hardly shows, and it never jumps when two lamps change places.
            let way = lamp.from + vec2(0.05, -0.04);
            let f = way / way.length().max(0.01) * vec2(-0.82, -0.36) * (0.3 + 0.7 * (lamp.from.length() / 0.4).min(1.));
            // A lamp level with a body would press its shadow into a hair.
            vec2(f.x, if f.y < 0. { f.y.min(-0.1) } else { f.y.max(0.1) })
        };
        Body {
            coat: Coat { frame, ..default() }, tint: [0., 0., 0., a], grid: CARD_GRID, size: vec3(1., 1., feet), fall: fall * vec2(h / w, 1.), bones: limb::STILL, pose: None, show: Shown::All,
            at: self.place(x, y), angle: 0., scale: vec2(w, h) * self.size(y),
        }
    }
    /// A figure upside down in the water that begins below it. `y` is the ground under its feet.
    pub fn mirror(&mut self, p: &Puppet, y: f32, l: Vec3, pools: &[Vec2]) {
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        let mut body = self.lying(count, limb::have(count as u32, p.now), p.face < 0., feet, p.x, y * 2. - p.y, p.h * aspect, p.h, 0., Lamp::default());
        body.coat.frame[1] = limb::have(count as u32, p.was) as f32;
        body.coat.frame[2] = p.mix.clamp(0., 1.);
        bend(self.art, p, &mut body);
        self.sink(&p.sheet, body, l, pools);
    }
    /// The same for something that does not move.
    #[expect(clippy::too_many_arguments)]
    pub fn mirror_of(&mut self, name: &str, flip: bool, x: f32, y: f32, w: f32, h: f32, l: Vec3, pools: &[Vec2]) {
        let body = self.lying(1., 0, flip, 0.985, x, y, w, h, 0., Lamp::default());
        self.sink(name, body, l, pools);
    }
    /// Lays a body into the water: it trembles, fades with the depth, and ends where the pools end.
    fn sink(&mut self, sheet: &str, mut body: Body, l: Vec3, pools: &[Vec2]) {
        if plain() { return }
        let (reach, k) = (body.scale.max_element(), self.lens.1);
        let lie = self.lie;
        if lie != Lie::Page { self.lie = Lie::Ground }
        // The middle of each pool, and how far its sides are from there.
        let near: Vec<(Vec2, Vec2)> = pools.iter().map(|q| {
            let at = self.place(q.x, q.y);
            (at, vec2(HEX.x * 0.5 * self.size(q.y), (self.place(q.x, q.y + HEX.y * 0.5).y - self.place(q.x, q.y - HEX.y * 0.5).y) * 0.5))
        }).filter(|(q, hex)| (q.x - body.at.x).abs() < reach * 0.5 + hex.x && (-hex.y..reach + hex.y).contains(&(q.y - body.at.y))).collect();
        self.lie = lie;
        if near.is_empty() { return }
        body.fall = vec2(0., 0.7);
        body.tint = (l * vec3(0.62, 0.8, 0.84)).extend(0.62).to_array();
        let (at, deep) = (body.at, body.scale.y * 0.7);
        self.lay(Layer::Figure, sheet, body);
        let mut piece = self.sheet.pieces.pop().unwrap();
        let (faces, mut old) = (self.sheet.faces.split_off(piece.first as usize), self.sheet.corners.split_off(piece.corner as usize));
        for c in &mut old {
            c.col[3] *= 1. - 0.8 * ((c.at[1] - at.y) / deep).clamp(0., 1.);
            c.at[0] += ((c.at[1] / k) * 0.16 + self.now * 2.6).sin() * 1.8 * k;
        }
        const SIDES: [Vec2; 6] = [vec2(1., 0.), vec2(-1., 0.), vec2(0.5, 1.), vec2(-0.5, 1.), vec2(0.5, -1.), vec2(-0.5, -1.)];
        let (mut cut, mut was): (Vec<Corner>, Vec<Corner>) = default();
        for (q, hex) in near {
            let out = |c: &Corner, side: Vec2| ((Vec2::from(c.at) - q) / hex).dot(side) - 1.;
            // One bit for every side a corner lies outside of.
            let far: Vec<u8> = old.iter().map(|c| SIDES.iter().enumerate().fold(0, |m, (i, &s)| m | ((out(c, s) > 0.) as u8) << i)).collect();
            for f in faces.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| (f[i] - piece.corner) as usize);
                // Most triangles do not touch this pool at all.
                if far[a] & far[b] & far[c] != 0 { continue }
                cut.clear();
                cut.extend([old[a], old[b], old[c]]);
                // The sides it crosses, one after the other. What is outside of one of them goes.
                for (_, &side) in SIDES.iter().enumerate().filter(|(i, _)| (far[a] | far[b] | far[c]) >> i & 1 == 1) { clip(&mut cut, &mut was, |c| out(c, side)) }
                if cut.len() < 3 { continue }
                let n = self.sheet.corners.len() as u32;
                self.sheet.faces.extend((1..cut.len() as u32 - 1).flat_map(|i| [n, n + i, n + i + 1]));
                self.sheet.corners.append(&mut cut);
            }
        }
        piece.count = self.sheet.faces.len() as u32 - piece.first;
        if piece.count > 0 { self.sheet.pieces.push(piece) }
    }
    /// Cuts everything painted since piece `from` to a frame on the page.
    pub fn trim(&mut self, from: usize, r: Rect) {
        let r = Rect::from_corners(self.place(r.min.x, r.min.y), self.place(r.max.x, r.max.y));
        let out = |c: &Corner, side: usize| [r.min.x - c.at[0], c.at[0] - r.max.x, r.min.y - c.at[1], c.at[1] - r.max.y][side];
        let Sheet { corners, faces, pieces } = &mut self.sheet;
        let Some((first, base)) = pieces.get(from).map(|p| (p.first, p.corner)) else { return };
        let (all, old) = (faces.split_off(first as usize), corners.split_off(base as usize));
        let (mut cut, mut was): (Vec<Corner>, Vec<Corner>) = default();
        // Where a corner went that lies inside.
        let mut kept = vec![u32::MAX; old.len()];
        // Which sides a corner lies beyond, a bit each. Most of a body is nowhere near its head.
        let beyond: Vec<u8> = old.iter().map(|c| (0..4).map(|side| ((out(c, side) > 0.) as u8) << side).sum()).collect();
        for p in &mut pieces[from..] {
            let own = &all[(p.first - first) as usize..][..p.count as usize];
            (p.first, p.corner) = (faces.len() as u32, corners.len() as u32);
            for f in own.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| beyond[(f[k] - base) as usize]);
                if a & b & c != 0 { continue }
                if a | b | c == 0 {
                    for &i in f {
                        let to = &mut kept[(i - base) as usize];
                        if *to == u32::MAX { *to = corners.len() as u32; corners.push(old[(i - base) as usize]) }
                        faces.push(*to);
                    }
                    continue;
                }
                cut.clear();
                cut.extend(f.iter().map(|&i| old[(i - base) as usize]));
                for side in 0..4 { clip(&mut cut, &mut was, |c| out(c, side)) }
                if cut.len() < 3 { continue }
                let n = corners.len() as u32;
                faces.extend((1..cut.len() as u32 - 1).flat_map(|i| [n, n + i, n + i + 1]));
                corners.append(&mut cut);
            }
            p.count = faces.len() as u32 - p.first;
        }
        pieces.retain(|p| p.count > 0);
    }
    /// Turns everything painted since piece `from` round a place of the page and puts it down at another: somebody falls over.
    pub fn topple(&mut self, from: usize, foot: Vec2, to: Vec2, angle: f32) {
        let (foot, to, turn) = (self.place(foot.x, foot.y), self.place(to.x, to.y), Vec2::from_angle(angle));
        let Some(base) = self.sheet.pieces.get(from).map(|p| p.corner) else { return };
        for c in &mut self.sheet.corners[base as usize..] { c.at = (to + turn.rotate(Vec2::from(c.at) - foot)).into() }
    }
    /// The shadow a figure throws on the ground at `y`.
    pub fn shade(&mut self, p: &Puppet, y: f32, a: f32) {
        // Under a body from the studio lies the soft dark of the ground it stands on.
        if self.art.solid.is_some() && p.sheet.starts_with("units/") {
            return self.pic("gen/glow", p.x, y - p.h * 0.01, p.h * 0.95, p.h * 0.2, 0x030608, (1.5 * a).min(0.9));
        }
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        let mut body = self.lying(count, limb::have(count as u32, p.now), p.face < 0., feet, p.x, y, p.h * aspect, p.h, a, p.lamp);
        bend(self.art, p, &mut body);
        self.lay(Layer::Shadow, &p.sheet, body);
    }
    /// Something that stands in the valley. Only the wind moves it.
    #[expect(clippy::too_many_arguments)]
    pub fn lit(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, flip: bool, l: Vec3, lamp: Lamp, sway: f32) {
        if lamp != Lamp::default() {
            let coat = Coat { frame: [0., 0., 1., if flip { -1. } else { 1. }], lamp: lamp.from.extend(lamp.sun).extend(0.).to_array(), hue: lamp.hue.extend(0.).to_array(), warp: [sway, 0., 0., 0.], ..default() };
            let body = Body {
                coat, tint: l.extend(1.).to_array(), grid: CARD_GRID, size: vec3(1., 1., 1.), fall: Vec2::ZERO, bones: limb::STILL, pose: None, show: Shown::All,
                at: self.place(x, y), angle: 0., scale: vec2(w, h) * self.size(y),
            };
            return self.lay(Layer::Figure, name, body);
        }
        let image = self.art.get(name);
        self.paint(image, if flip { MIRRORED } else { WHOLE }, x, y, w, h, 0., l.extend(1.).to_array());
    }
    pub fn puppet(&mut self, p: &Puppet) {
        if p.fade <= 0. {
            return;
        }
        let told = self.falls(vec2(p.x, p.y)).filter(|_| p.lamp == Lamp::default()).map(|(light, lamp)| Puppet { light: p.light * light, lamp, ..p.clone() });
        let p = told.as_ref().unwrap_or(p);
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        let k = self.size(p.y);
        let wide = p.face.abs().max(0.12) / p.squash.max(0.3).sqrt();
        // Fire is brighter than the page, so that it glows.
        let [r, g, b, a] = ink(p.tint, p.fade.min(1.));
        let hot = if p.sheet == "props/flame" && !plain() { 1.8 } else { 1. };
        let mut body = Body {
            coat: Coat {
                frame: [limb::have(count as u32, p.now) as f32, limb::have(count as u32, p.was) as f32, p.mix.clamp(0., 1.), count * if p.face < 0. { -1. } else { 1. }],
                flash: ink(p.flash.0, p.flash.1.clamp(0., 1.)),
                glow: ink(p.glow.0, p.glow.1.clamp(0., 1.)),
                warp: [p.sway, p.breath, p.grey, p.burn],
                lamp: p.lamp.from.extend(p.lamp.sun).extend(0.).to_array(),
                hue: p.lamp.hue.extend(0.).to_array(),
            },
            tint: [r * p.light.x * hot, g * p.light.y * hot, b * p.light.z * hot, a], grid: CARD_GRID, size: vec3(1., 1., feet), fall: Vec2::ZERO, bones: limb::STILL, pose: None, show: Shown::All,
            at: self.place(p.x, p.y) - Vec2::from_angle(p.lean).rotate(vec2(0., (feet - 0.5) * p.h * p.squash * k)),
            angle: p.lean,
            scale: vec2(p.h * aspect * wide, p.h * p.squash) * k,
        };
        bend(self.art, p, &mut body);
        if body.pose.is_some() {
            // Bones carry the lean and the squash, and the feet stay where they are.
            body.at = self.place(p.x, p.y) - vec2(0., (feet - 0.5) * p.h * k);
            body.angle = 0.;
            body.scale = vec2(p.h * aspect * p.face.abs().max(0.12), p.h) * k;
        }
        self.lay(Layer::Figure, &p.sheet, body);
    }
    /// The same body as a picture from the studio, if there is a model of it. With `face` only the head, in a square of that size around the place of the figure.
    pub fn filmed(&mut self, p: &Puppet, k: &nights_rules::Kind, face: Option<(f32, f32)>) -> bool {
        if p.fade <= 0. { return true }
        let size = self.size(p.y);
        // One and a half points of the film for each of a full window.
        let sharp = 1.8 * size.max(0.2);
        let told = self.falls(vec2(p.x, p.y)).filter(|_| p.lamp == Lamp::default()).map_or(p.light, |(light, _)| p.light * light);
        let Some(shot) = self.art.solid.as_mut().and_then(|s| s.shoot(k, p, sharp, face.map(|f| f.0))) else { return false };
        let [r, g, b, a] = ink(p.tint, p.fade.min(1.));
        let coat = Coat { flash: ink(p.flash.0, p.flash.1.clamp(0., 1.)), warp: [0., 0., p.grey, p.burn], ..default() };
        let on = match face { Some((_, s)) => Rect::from_center_size(Vec2::ZERO, Vec2::splat(s)), None => shot.on };
        let turn = Vec2::from_angle(p.lean);
        let at = [on.min, vec2(on.max.x, on.min.y), vec2(on.min.x, on.max.y), on.max].map(|q| (self.place(p.x, p.y) + turn.rotate(q * vec2(1., if face.is_none() { p.squash } else { 1. })) * if face.is_none() { size } else { self.lens.1 }, 0.));
        self.sheet.piece(Layer::Cast, 0, 0, coat, false);
        let n = self.sheet.corners.len() as u32;
        self.sheet.pieces.last_mut().unwrap().count += 6;
        self.sheet.faces.extend([n, n + 1, n + 2, n + 1, n + 3, n + 2]);
        let uv = [shot.uv.min, vec2(shot.uv.max.x, shot.uv.min.y), vec2(shot.uv.min.x, shot.uv.max.y), shot.uv.max];
        self.sheet.corners.extend(at.iter().zip(uv).map(|(q, uv)| Corner { at: q.0.to_array(), uv: uv.to_array(), col: [r * told.x, g * told.y, b * told.z, a], far: 0. }));
        true
    }
    /// Where joints of a figure are right now, as places for `place`: whatever it wears hangs there. None for a figure without bones.
    pub fn joints<const N: usize>(&self, p: &Puppet, which: [usize; N]) -> Option<[Vec2; N]> {
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        let rig = self.art.rigs.get(&p.sheet).filter(|r| r.poses() as f32 == count)?;
        let side = if p.face < 0. { -1. } else { 1. };
        let (shown, bones) = rig.stand(p, side);
        let size = vec2(p.h * aspect * p.face.abs().max(0.12) * side, p.h);
        Some(which.map(|i| vec2(p.x, p.y) + (rig.joint(shown, &bones, i) / vec2(rig.wide, limb::CELL) - vec2(0.5, feet)) * size))
    }
    /// Bends the skin over the bones and puts it on the page.
    fn lay(&mut self, kind: Layer, sheet: &str, mut b: Body) {
        let image = self.art.get(sheet);
        let rig = self.art.rigs.get(sheet);
        let skin = b.pose.and_then(|i| Some(rig?.skin(i))).unwrap_or(&self.art.card);
        let cut = rig.filter(|_| b.show != Shown::All);
        if kind == Layer::Shadow { b.coat.warp = [b.size.z, 0., 0., 0.] }
        let (n, turn, mirror) = (self.sheet.corners.len() as u32, Vec2::from_angle(b.angle), b.coat.frame[3].signum());
        let deep = self.depth(if let Lie::Foot(f) = self.lie { f.y } else { 246. });
        self.sheet.piece(kind, image, self.art.all[image as usize].relief, b.coat, deep > 0.);
        // Whatever is sewn on is one square: it has no corner in its middle to look through, so it gets clear as a whole.
        let whole = if b.pose.is_none() { seen(&self.holes, b.at) } else { 1. };
        self.sheet.corners.extend(skin.corners.iter().map(|c| {
            let uv = vec2(c[0] as f32, c[1] as f32) * b.grid.xy() + b.grid.zw();
            let at = (uv * b.size.truncate()).extend(1.).extend(0.);
            let mut to = Vec2::ZERO;
            for k in 0..4 {
                let (bone, share) = (c[2 + k] as usize * 2, c[6 + k] as f32 / 255.);
                if share > 0. { to += share * vec2(b.bones[bone].dot(at), b.bones[bone + 1].dot(at)) }
            }
            to /= b.size.truncate();
            let mut q = vec2((to.x - 0.5) * mirror, to.y - 0.5);
            if b.fall != Vec2::ZERO {
                // The same body laid down.
                let up = b.size.z - to.y;
                q = vec2(q.x, 0.) + b.fall * up;
            }
            let at = b.at + turn.rotate(q * b.scale);
            let [r, g, blue, a] = b.tint;
            Corner { at: at.to_array(), uv: uv.to_array(), col: [r, g, blue, a * whole.min(seen(&self.holes, at)) * cut.map_or(1., |r| r.shows(b.show, c))], far: deep }
        }));
        let Sheet { corners, faces, pieces } = &mut self.sheet;
        let first = faces.len();
        if kind == Layer::Shadow {
            // Folded skin lies three deep, and every layer darkens the ground again: black dashes. The turned one goes, and one of the others with it.
            let way = (-mirror * b.fall.y).signum();
            let whole = 0.2 * (b.fall.y * b.scale.x * b.scale.y).abs();
            let cross = |[a, b, c]: [Vec2; 3]| (b - a).perp_dot(c - a);
            let at = |f: &[u32]| [corners[f[0] as usize].at, corners[f[1] as usize].at, corners[f[2] as usize].at].map(Vec2::from);
            let mut turned = vec![];
            for f in skin.faces.chunks_exact(3).map(|f| [n + f[0], n + f[1], n + f[2]]) {
                let (on, own) = (at(&f), cross(f.map(|i| Vec2::from(corners[i as usize].uv))));
                if cross(on) * way * own.signum() > whole * own.abs() { faces.extend(f) } else { turned.push((on.into_iter().sum::<Vec2>() / 3., false)) }
            }
            // A few of them for thousands of faces: by their x, so that each face asks only those within its width.
            turned.sort_by(|(a, _), (b, _)| a.x.total_cmp(&b.x));
            let (span, mut keep) = (turned.first().zip(turned.last()).map_or((0., -1.), |(a, b)| (a.0.x, b.0.x)), first);
            for r in (first..if turned.is_empty() { first } else { faces.len() }).step_by(3) {
                let on @ [a, b, c] = at(&faces[r..r + 3]);
                let (low, high) = (a.x.min(b.x).min(c.x), a.x.max(b.x).max(c.x));
                let mut twice = false;
                if high >= span.0 && low <= span.1 {
                    let from = turned.partition_point(|(m, _)| m.x < low);
                    for (m, seen) in turned[from..].iter_mut().take_while(|(m, _)| m.x <= high) {
                        if (0..3).all(|k| cross([on[k], on[(k + 1) % 3], *m]) * way > 0.) { twice |= std::mem::replace(seen, true) }
                    }
                }
                if !twice {
                    faces.copy_within(r..r + 3, keep);
                    keep += 3;
                }
            }
            if !turned.is_empty() { faces.truncate(keep) }
        } else if cut.is_some() {
            faces.extend(skin.faces.chunks_exact(3).map(|f| [n + f[0], n + f[1], n + f[2]]).filter(|f| f.iter().any(|&i| corners[i as usize].col[3] > 0.)).flatten())
        } else { faces.extend(skin.faces.iter().map(|i| n + i)) }
        pieces.last_mut().unwrap().count += (faces.len() - first) as u32;
    }

    // ---- words

    #[expect(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, font: usize, align: i8, v: impl ToString) {
        self.write(self.place(x.round(), y.round()), px, 1., ink(c, a), font, align, &v.to_string());
    }
    /// Words around `at`. They are drawn for size `px` and grow from there without new glyphs.
    #[expect(clippy::too_many_arguments)]
    fn write(&mut self, at: Vec2, px: f32, grow: f32, col: [f32; 4], font: usize, align: i8, v: &str) {
        // Letters are drawn at the size of the screen.
        let sharp = (px * self.dots * 4.).round().max(16.) / 4.;
        let k = px / sharp * grow * self.lens.1;
        // Where nothing moves or grows, they stand on whole pixels.
        let still = grow * self.lens.1 == 1. && self.off == Vec2::ZERO && (k * self.dots - 1.).abs() < 0.02;
        let rows = v.lines().count() as f32;
        for (i, row) in v.lines().enumerate() {
            let line = self.art.letters.line(font, sharp, row);
            let pen = vec2(line.wide * (align as f32 + 1.) * -0.5, line.foot + (i as f32 - (rows - 1.) * 0.5) * sharp * 1.2);
            if cfg!(test) && col[3] > 0.5 { self.words.push((Rect::from_center_size(at + vec2(pen.x + line.wide * 0.5, (i as f32 - (rows - 1.) * 0.5) * sharp * 1.2) * k, vec2(line.wide, sharp * 0.7) * k), row.into())) }
            let screen = |p: Vec2| (p - vec2(800., 450.)) * self.dots + self.view * self.dots * 0.5;
            let start = if still { (screen(at) + pen).round() } else { pen };
            for &(id, gx, gy) in &line.glyphs {
                let (whole, part) = Letters::stand(gx);
                let Some(g) = self.art.letters.glyph(font, sharp, id, part) else { continue };
                let corner = start + vec2(whole, -gy) + g.at;
                let size = g.cut.size();
                let to = |q: Vec2| if still { (q - self.view * self.dots * 0.5) / self.dots + vec2(800., 450.) } else { at + q * k };
                let image = self.art.words(g.page);
                let whole = letters::SHEET as f32;
                let four = [corner, corner + vec2(size.x, 0.), corner + vec2(0., size.y), corner + size].map(to);
                self.sheet.square(Layer::Picture, image, four.map(|p| (p, 0.)), Rect { min: g.cut.min / whole, max: g.cut.max / whole }, col);
            }
        }
    }
    pub fn center(&mut self, x: f32, y: f32, px: f32, c: u32, v: impl ToString) {
        self.text(x, y, px, c, 1., 0, 0, v)
    }
    pub fn left(&mut self, x: f32, y: f32, px: f32, c: u32, v: impl ToString) {
        self.text(x, y, px, c, 1., 0, -1, v)
    }
    pub fn cap(&mut self, x: f32, y: f32, px: f32, c: u32, v: impl ToString) {
        self.text(x, y, px, c, 1., 1, 0, v)
    }
    pub fn title(&mut self, x: f32, y: f32, px: f32, c: u32, v: impl ToString) {
        self.text(x, y, px, c, 1., 2, 0, v)
    }
    pub fn title_left(&mut self, x: f32, y: f32, px: f32, c: u32, v: impl ToString) {
        self.text(x, y, px, c, 1., 2, -1, v)
    }
    /// Words that lie on a painting, with a dark edge. Scales one font size so that popping numbers stay cheap.
    pub fn loud(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, v: impl ToString) {
        const BASE: f32 = 28.;
        let (v, at) = (v.to_string(), self.place(x.round(), y.round()));
        for (dx, dy, col, k) in [(-1.5, 1.5, INK, 0.8), (1.5, 2., INK, 0.8), (0., 0., c, 1.)] {
            self.write(at + vec2(dx, dy), BASE, px / BASE, ink(col, a * k), 1, 0, &v);
        }
    }
    /// Dark ink on something bright. It can fade with the thing it stands on.
    pub fn written(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, v: impl ToString) {
        self.text(x, y, px, c, a, 0, 0, v)
    }
    /// Centred words that fade, for captions between scenes.
    pub fn whisper(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, v: impl ToString) {
        if a > 0.01 {
            let v = v.to_string();
            self.text(x + 1.5, y + 2.5, px, INK, a * 0.85, 2, 0, &v);
            self.text(x, y, px, c, a, 2, 0, v);
        }
    }
    /// A quieter line under a heading, in letters that stay sharp when they are small.
    pub fn murmur(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, v: impl ToString) {
        if a <= 0.01 { return }
        let v = v.to_string();
        for (dx, dy) in [(-1., 1.), (1.5, 2.)] { self.text(x + dx, y + dy, px, INK, a * 0.85, 1, 0, &v) }
        self.text(x, y, px, c, a, 1, 0, v);
    }
    /// Lines of at most `wide` letters. Returns how many there were.
    #[expect(clippy::too_many_arguments)]
    pub fn whisper_left(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, v: impl ToString) {
        if a > 0.9 {
            self.left(x, y, px, c, v)
        }
    }
    pub fn prose(&mut self, x: f32, y: f32, px: f32, c: u32, wide: usize, align: i8, v: &str) -> usize {
        let lines = wrap(v, wide);
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + i as f32 * px * 1.32, px, c, 1., 0, align, l);
        }
        lines.len()
    }

    // ---- pieces of the interface

    /// A thin line round a box, inside its edge.
    #[expect(clippy::too_many_arguments)]
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: u32, a: f32) {
        for k in [-1., 1.] {
            self.rect(x, y + k * (h - t) * 0.5, w, t, c, a);
            self.rect(x + k * (w - t) * 0.5, y, t, h - 2. * t, c, a);
        }
    }
    /// Smoked glass with a thin line round it.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32, lit: bool) {
        if cfg!(test) { self.cards.push((self.words.len(), Rect::from_center_size(vec2(x, y), vec2(w, h)))) }
        self.rect(x + 3., y + 7., w + 2., h + 2., 0x000000, 0.35);
        self.rect(x, y, w, h, if lit { 0x1b1b18 } else { 0x121311 }, 0.94);
        self.glyph(Icon::ShadeTop, x, y - h * 0.3, w, h * 0.4, 0x4a4840, 0.3);
        self.frame(x, y, w, h, 1.5, if lit { GOLD } else { RIM }, 1.);
    }
    /// A small plain panel for things that appear under the cursor.
    pub fn slab(&mut self, x: f32, y: f32, w: f32, h: f32) {
        if cfg!(test) { self.cards.push((self.words.len(), Rect::from_center_size(vec2(x, y), vec2(w, h)))) }
        self.rect(x + 2., y + 5., w + 4., h + 4., 0x000000, 0.4);
        self.rect(x, y, w, h, 0x121311, 0.97);
        self.frame(x, y, w, h, 1.5, RIM, 1.);
    }
    /// A plate is pale when it is what you will want to press, and dark otherwise.
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, gold: bool, c: u32) {
        if cfg!(test) { self.cards.push((self.words.len(), Rect::from_center_size(vec2(x, y), vec2(w, h)))) }
        let [r, g, b, _] = ink(c, 1.);
        self.rect(x + 2., y + 4., w, h, 0x000000, 0.4);
        self.rect(x, y, w, h, if gold { blend(0x000000, 0xd9cfb6, (r + g + b) / 3.) } else { 0x191a17 }, if gold { 1. } else { 0.92 });
        self.glyph(Icon::ShadeTop, x, y - h * 0.25, w, h * 0.5, if gold { 0xffffff } else { 0x55534a }, 0.3);
        self.frame(x, y, w, h, 1.5, if gold { 0xfff6e0 } else { blend(RIM, BONE, (r + g + b) / 3. - 0.6) }, 1.);
    }
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, cmd: Cmd, gold: bool) -> bool {
        let over = self.hit(x, y, w, h, cmd);
        if gold { self.gold.push(cmd) }
        let y = y - over as i32 as f32 * 2.;
        if over {
            self.glow(x, y, w * 1.25, GOLD, 0.16);
        }
        self.plate(x, y, w, h, gold, if over { WHITE } else { 0xdedad2 });
        let c = match (gold, over) {
            (true, _) => 0x1c1a15,
            (false, true) => WHITE,
            (false, false) => MILK,
        };
        self.cap(x, y - 1., (h * 0.36).clamp(17., 27.), c, label);
        over
    }
    pub fn small(&mut self, x: f32, y: f32, i: Icon, cmd: Cmd, name: &str) {
        let over = self.disc(x, y, cmd, name);
        self.glyph(i, x, y, 24., 24., if over { WHITE } else { MILK }, 1.);
    }
    /// The round setting of a small button. What it shows comes on top.
    pub fn disc(&mut self, x: f32, y: f32, cmd: Cmd, name: &str) -> bool {
        let over = self.hit(x, y, 48., 48., cmd);
        self.glyph(Icon::Dot, x, y, 46., 46., INK, if over { 0.95 } else { 0.7 });
        self.glyph(Icon::Halo, x, y, 48., 48., if over { GOLD } else { RIM }, 0.9);
        if over {
            self.tip = Some((name.into(), String::new()));
        }
        over
    }
    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, now: f32, lag: f32, c: u32) {
        // Large ones lie in a thin line.
        let rim = if h >= 13. { 1.5 } else { 0. };
        self.rect(x, y, w + 4. + rim * 2., h + 4. + rim * 2., 0x070707, 0.95);
        if rim > 0. {
            self.rect(x, y, w + 2. + rim * 1.5, h + 2. + rim * 1.5, RIM, 1.);
            self.rect(x, y, w + 2., h + 2., 0x070707, 1.);
        }
        self.rect(x, y, w, h, 0x24251f, 1.);
        // Light from above, shade below, and a bright edge where it ends.
        let mut fill = |k: f32, c: u32| {
            let f = w * k.clamp(0., 1.);
            let mid = x - (w - f) * 0.5;
            self.rect(mid, y, f, h, c, 1.);
            self.stamp("gen/fade", None, mid, y - h * 0.26, f, h * 0.48, 0., WHITE, 0.4);
            self.stamp("gen/fade", None, mid, y + h * 0.2, f, h * 0.6, std::f32::consts::PI, 0x12060a, 0.55);
            if f > 6. && h >= 13. { self.rect(x - w * 0.5 + f - 1., y, 2., h, WHITE, 0.4) }
        };
        fill(lag.max(now), 0xfff0c8);
        fill(now, c);
        self.stamp("gen/fade", None, x, y - h * 0.25, w, h * 0.5, 0., 0x000000, 0.35 * (1. - now.max(lag)).clamp(0., 1.));
    }
    /// A square picture in a thin line.
    pub fn badge(&mut self, icon: &str, x: f32, y: f32, s: f32, c: u32) {
        self.rect(x, y, s + 4., s + 4., 0x070707, 1.);
        self.rect(x, y, s + 2., s + 2., blend(0x000000, RIM, (c >> 16 & 255) as f32 / 255.), 1.);
        self.pic(&format!("icons/{icon}"), x, y, s, s, c, 1.);
    }
    pub fn key(&mut self, x: f32, y: f32, label: &str) {
        self.glyph(Icon::Dot, x, y, 25., 25., 0x070707, 0.95);
        self.glyph(Icon::Halo, x, y, 26., 26., RIM, 1.);
        self.cap(x, y, 14., MILK, label);
    }
    pub fn tooltip(&mut self) {
        let Some((title, body)) = self.tip.take().filter(|_| !self.still) else { return };
        let mut lines: Vec<String> = body.lines().flat_map(|l| even(l, 40)).collect();
        let more = crate::card::gloss(&body);
        lines.extend(more.iter().flat_map(|l| even(l, 40)));
        let own = lines.len() - more.iter().map(|l| even(l, 40).len()).sum::<usize>();
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(title.chars().count() + 3);
        let w = (longest as f32 * 8.7 + 44.).max(120.);
        let h = 42. + lines.len() as f32 * 23. + if lines.is_empty() { 0. } else { 6. };
        let x = self.mouse.x.clamp(w * 0.5 + 12., 1588. - w * 0.5);
        // Over the bottom bar it sits above the action points.
        let y = if let Some((top, low)) = self.clear.take() {
            if top > h + 20. { top - h * 0.5 - 10. } else { low + h * 0.5 + 10. }
        } else if self.mouse.y > 750. {
            746. - h * 0.5
        } else if self.mouse.y > h + 60. {
            self.mouse.y - h * 0.5 - 30.
        } else {
            self.mouse.y + h * 0.5 + 34.
        };
        self.slab(x, y, w, h);
        self.cap(x, y - h * 0.5 + 22., 18., GOLD, title);
        for (i, l) in lines.iter().enumerate() {
            self.center(x, y - h * 0.5 + 50. + i as f32 * 23., 17., if i < own { MILK } else { GRAY }, l);
        }
    }
}

pub fn wrap(v: &str, wide: usize) -> Vec<String> {
    let mut lines = vec![];
    for part in v.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            if !line.is_empty() && line.chars().count() + word.chars().count() >= wide {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ')
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

/// The same in lines of about the same length, so that no single word is left over.
pub fn even(v: &str, wide: usize) -> Vec<String> {
    let least = wrap(v, wide).len();
    (wide / 2..=wide).map(|w| wrap(v, w)).find(|l| l.len() == least).unwrap()
}

const WHOLE: Rect = Rect { min: Vec2::ZERO, max: Vec2::ONE };
const MIRRORED: Rect = Rect { min: Vec2::X, max: Vec2::Y };

impl Art {
    /// Loads what every page needs and draws the hex stencils.
    pub fn new() -> Self {
        let root = crate::assets();
        let names = |dir: &str| {
            let all = std::fs::read_dir(root.join(dir)).into_iter().flatten().flatten().map(|e| e.path());
            all.filter(|p| p.extension().is_some_and(|e| e == "png")).filter_map(|p| Some(format!("{dir}/{}", p.file_stem()?.to_str()?))).collect::<Vec<_>>()
        };
        let sheets = names("units").into_iter().filter_map(|n| sized(&root.join(format!("{n}.png"))).map(|s| (n, s.x / s.y))).collect();
        let (ask, asked) = mpsc::channel::<(u32, std::path::PathBuf)>();
        let (done, ready) = mpsc::channel();
        // Reading happens away from the picture on screen: a valley needs thirty paintings at once.
        let asked = Arc::new(Mutex::new(asked));
        for _ in 0..4 {
            let (asked, done) = (asked.clone(), done.clone());
            std::thread::spawn(move || loop {
                let Ok((id, path)) = asked.lock().unwrap().recv() else { break };
                match read(id, &path) {
                    Ok(p) => if done.send(p).is_err() { break },
                    Err(e) => eprintln!("Can't read {}: {e}", path.display()),
                }
            });
        }
        let font = |n: &str| std::fs::read(root.join(format!("fonts/{n}.ttf"))).unwrap_or_default();
        let mut art = Art {
            ids: default(), all: vec![], ask, ready, gone: vec![], made: vec![], sheets,
            letters: Letters::new(["Lato-Bold", "Lato-Heavy", "NotoSerifDisplay-Bold"].map(font)),
            rigs: std::fs::read(root.join("rig/figures.bin")).ok().and_then(|f| limb::load(&f)).unwrap_or_default(),
            card: limb::quad(),
            lost: vec![], solid: None,
        };
        art.draw("gen/white", 4, 4, |_| 1.);
        art.draw("gen/fade", 4, 64, |p| 0.5 - p.y);
        art.draw("gen/strand", 4, 16, |p| ((0.5 - p.y.abs()) * 8.).min(1.));
        // Hexes by the band they fill, in texels from the edge.
        for (name, from, to) in [("gen/hex", 3., 999.), ("gen/ring", 1., 8.), ("gen/grid", -2., 2.2)] {
            art.draw(name, 256, 197, |p| {
                // Undo the tilt of the board, then measure to the nearest of the six sides.
                let p = p * vec2(1., 2. / 3f32.sqrt());
                let d = (0..3).map(|i| (Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3).dot(p)).abs()).fold(0., f32::max);
                let edge = (0.5 - d) * 256.;
                ((edge - from) / 1.6).clamp(0., 1.) * ((to - edge) / 1.6).clamp(0., 1.)
            });
        }
        let far = |p: Vec2, i: usize| (0.5 - Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3).dot(p * vec2(1., 2. / 3f32.sqrt()))) * 126.;
        let rim = move |p: Vec2| (0..6).map(|i| far(p, i)).fold(999., f32::min);
        art.draw("gen/groove", 256, 197, move |p| ((2.6 - rim(p)) / 1.4).clamp(0., 1.) * (rim(p) / 0.3 + 0.6).clamp(0., 1.));
        art.draw("gen/soft", 256, 197, move |p| (rim(p) / 0.8).clamp(0., 1.) * (-rim(p).max(0.) / 11.).exp());
        for i in 0..6 {
            art.draw(&format!("gen/side{i}"), 256, 197, move |p| (rim(p) / 0.8 + 0.5).clamp(0., 1.) * ((3.4 - far(p, i)).clamp(0., 1.) + 0.55 * (-far(p, i).max(0.) / 7.).exp()).min(1.));
        }
        for i in 0..6 {
            art.draw(&format!("gen/bank{i}"), 256, 197, move |p| (rim(p) / 0.8).clamp(0., 1.) * (-far(p, i).max(0.) / 12.).exp());
        }
        // A shock that runs over the ground: a crisp front, and what it leaves behind it.
        art.draw("gen/wave", 256, 256, |p| {
            let d = 0.92 - p.length() * 2.;
            if d < 0. { (-(d / 0.022).powi(2)).exp() } else { 0.75 * (-d / 0.035).exp() + 0.25 * (-d / 0.16).exp() }
        });
        // Light falls off softly; blending happens in linear space, so the tail has to be long.
        art.draw("gen/glow", 192, 192, |p| (1. - p.length() * 2.).max(0.).powf(2.6));
        // Dark all round and nothing in the middle.
        art.draw("gen/hole", 512, 512, |p| ease((p.length() * 2. - 0.035) / 0.11));
        for n in ["icons", "ui", "props"].into_iter().flat_map(names) {
            art.get(&n);
        }
        art
    }
    /// A white picture whose alpha is a function of the place, from -0.5 to 0.5 each way.
    fn draw(&mut self, name: &str, w: u32, h: u32, alpha: impl Fn(Vec2) -> f32) {
        let at = |x: u32, y: u32| vec2((x as f32 + 0.5) / w as f32 - 0.5, (y as f32 + 0.5) / h as f32 - 0.5);
        let bytes = (0..h).flat_map(|y| (0..w).map(move |x| at(x, y))).flat_map(|p| [255, 255, 255, (alpha(p) * 255.) as u8]).collect();
        let id = self.enter(name, vec2(w as f32, h as f32));
        self.made.push(Painting { id, w, h, copies: 1, bytes });
    }
}
/// Reads a painting and gives it smaller copies of itself, so that figures stay crisp and never shimmer.
fn read(id: u32, path: &std::path::Path) -> Result<Painting, Box<dyn std::error::Error>> {
    let mut png = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path)?));
    png.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut png = png.read_info()?;
    let mut bytes = vec![0; png.output_buffer_size().ok_or("too large")?];
    let info = png.next_frame(&mut bytes)?;
    bytes.truncate(info.buffer_size());
    if info.color_type == png::ColorType::GrayscaleAlpha {
        bytes = bytes.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect();
    }
    let (mut w, mut h, mut copies) = (info.width as usize, info.height as usize, 1);
    // A slope is a number and not a colour.
    let slope = path.components().any(|c| c.as_os_str() == "relief");
    while w >= 32 && h >= 32 {
        let at = bytes.len() - w * h * 4;
        let small = shrink(&bytes[at..], w, h, slope);
        bytes.extend(small);
        (w, h) = (w / 2, h / 2);
        copies += 1;
    }
    Ok(Painting { id, w: info.width, h: info.height, copies, bytes })
}
/// Halves an RGBA picture. Clear pixels lend no colour, so cut-outs get no dark fringe.
fn shrink(from: &[u8], w: usize, h: usize, slope: bool) -> Vec<u8> {
    let (nw, nh) = (w / 2, h / 2);
    let mut out = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        for x in 0..nw {
            let k = (y * 2 * w + x * 2) * 4;
            let four = [k, k + 4, k + w * 4, k + w * 4 + 4];
            let a: u32 = four.iter().map(|&i| from[i + 3] as u32).sum();
            for c in 0..3 {
                let sum: u32 = four.iter().map(|&i| (from[i + c] as u32).pow(if slope { 1 } else { 2 }) * from[i + 3] as u32).sum();
                out.push(if a == 0 { 0 } else if slope { (sum / a) as u8 } else { (sum / a).isqrt() as u8 });
            }
            out.push((a / 4) as u8);
        }
    }
    out
}

#[test]
fn clear_pixels_never_darken_a_smaller_copy() {
    let mut p = vec![0u8; 16];
    p[..4].copy_from_slice(&[200, 100, 50, 255]);
    assert_eq!(shrink(&p, 2, 2, false), [200, 100, 50, 63]);
}
#[test]
fn words_wrap_without_losing_any() {
    let v = "The first hunter to hit you is stunned.";
    let lines = wrap(v, 16);
    assert!(lines.iter().all(|l| l.len() <= 16));
    assert_eq!(lines.join(" "), v);
}

#[test]
fn what_is_cut_to_a_frame_is_exactly_what_lies_in_it() {
    let mut art = Art::new();
    // Inside, over one side, over a corner of the frame, all over it, beside it and slantwise beside it.
    for (x, y, s, area) in [(500., 400., 40., 1600.), (550., 400., 40., 800.), (550., 450., 40., 400.), (500., 400., 900., 10000.), (700., 400., 40., 0.), (580., 480., 40., 0.)] {
        let mut p = Canvas::new(&mut art, vec2(-9999., -9999.), vec2(1600., 900.), 1.);
        p.rect(x, y, s, s, WHITE, 1.);
        p.trim(0, Rect::from_center_size(vec2(500., 400.), Vec2::splat(100.)));
        let Sheet { corners, faces, .. } = &p.sheet;
        let left: f32 = faces.chunks_exact(3).map(|f| { let [a, b, c] = [0, 1, 2].map(|k| Vec2::from(corners[f[k] as usize].at)); (b - a).perp_dot(c - a).abs() / 2. }).sum();
        assert!((left - area).abs() < 1., "{left} of {area} is left");
    }
}

/// However a beast bends, its shadow lies on the ground once, not in a pile that turns black.
#[test]
fn shadows_do_not_pile_up() {
    let mut art = Art::new();
    for sheet in ["units/moth-1", "units/fox-1", "units/boar-1"] {
        let (mut all, mut deep) = (0, 0);
        for now in 0..art.cut(sheet).0 as u32 {
            let mut p = Canvas::new(&mut art, vec2(-9999., -9999.), vec2(1600., 900.), 1.);
            p.shade(&Puppet { sheet: sheet.into(), now, was: 0, mix: 0.7, h: 170., ..default() }, 600., 0.8);
            let Sheet { corners, faces, .. } = &p.sheet;
            let tri: Vec<[Vec2; 3]> = faces.chunks_exact(3).map(|f| [0, 1, 2].map(|k| corners[f[k] as usize].at.into())).collect();
            for t in tri.iter().step_by(5) {
                let m = (t[0] + t[1] + t[2]) / 3.;
                let on = tri.iter().filter(|t| { let side = [0, 1, 2].map(|k| (t[(k + 1) % 3] - t[k]).perp_dot(m - t[k]) > 0.); side[0] == side[1] && side[1] == side[2] }).count();
                all += 1;
                deep += (on > 2) as usize;
            }
        }
        assert!(all > 500 && deep * 1000 <= all * 2, "{sheet}: {deep} of {all} lie three deep");
    }
}
