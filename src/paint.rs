//! Immediate-mode painter: a page lists what it wants on screen every frame, pooled entities follow.
//! Everything uses a 1600 x 900 page with y pointing down.
use crate::{game::Cmd, limb};
use bevy::{
    asset::{AssetLoader, LoadContext, RenderAssetUsages, io::Reader},
    ecs::system::SystemParam,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, CompareFunction, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
    sprite::Anchor,
    mesh::MeshVertexBufferLayoutRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, MeshMaterial2d},
    text::LineBreak,
};

pub const GOLD: u32 = 0xf4c35a;
pub const CORAL: u32 = 0xff7558;
pub const BONE: u32 = 0xfff2dc;
pub const TEAL: u32 = 0x7fe0d6;
pub const MILK: u32 = 0xe9e1cf;
pub const GRAY: u32 = 0xa9b9b8;
pub const FAINT: u32 = 0x6f8286;
pub const INK: u32 = 0x0b151c;
pub const WHITE: u32 = 0xffffff;

pub fn ink(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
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
    Menu = 23,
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

#[derive(Resource)]
pub struct Art {
    server: AssetServer,
    fonts: [Handle<Font>; 3],
    images: HashMap<String, Handle<Image>>,
    /// Unit sheets that exist on disk, and how many times as wide as high they are.
    sheets: HashMap<String, f32>,
    quad: Handle<Mesh>,
    /// A stiff card for a figure without bones, and the skeletons of the others.
    card: Handle<Mesh>,
    rigs: HashMap<String, limb::Rig>,
}
impl Art {
    pub fn get(&mut self, name: &str) -> Handle<Image> {
        if let Some(h) = self.images.get(name) {
            return h.clone();
        }
        let h = self.server.load(format!("{name}.png"));
        self.images.insert(name.into(), h.clone());
        h
    }
    pub fn sheet(&self, name: &str) -> bool {
        self.sheets.contains_key(name)
    }
    /// Unit sheets grow: how many poses one has follows from its size.
    fn cut(&self, sheet: &str) -> (f32, f32, f32) {
        let (count, aspect, feet) = cut(sheet);
        (self.sheets.get(sheet).map_or(count, |w| (w / aspect).round().max(1.)), aspect, feet)
    }
    fn body(&mut self, of: &Option<(String, u32)>, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        of.as_ref().and_then(|(s, i)| Some(self.rigs.get_mut(s)?.mesh(*i, meshes))).unwrap_or_else(|| self.card.clone())
    }
    /// Lets go of unit sheets that nobody on the page wears any more.
    pub fn keep(&mut self, worn: &[String]) {
        self.images.retain(|k, _| !k.starts_with("units/") || worn.contains(k));
    }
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
    /// Its own clock. At 0 nothing moves by itself.
    pub t: f32,
    /// How far it lifts its head to look at something, in radians.
    pub look: f32,
    /// Which way everything loose trails, in pixels of the page.
    pub drag: Vec2,
    /// How far the body has moved off its feet.
    pub feet: Vec2,
    /// Rounds of a walk that its bones do alone, in the pose it has. See `limb::ROUND`.
    pub tread: f32,
}
impl Default for Puppet {
    fn default() -> Self {
        Self {
            sheet: String::new(), now: 0, was: 0, mix: 1., x: 0., y: 0., h: 150., face: 1., squash: 1., lean: 0., sway: 0., breath: 0.,
            tint: WHITE, fade: 1., flash: (WHITE, 0.), glow: (WHITE, 0.), grey: 0., burn: 0., light: Vec3::ONE,
            t: 0., look: 0., drag: Vec2::ZERO, feet: Vec2::ZERO, tread: 0.,
        }
    }
}
/// Poses on a sheet, cell width over height, and where the feet stand in the cell.
fn cut(sheet: &str) -> (f32, f32, f32) {
    match sheet {
        "units/lal" | "units/boran" | "units/saye" => (9., 560. / 512., 0.961),
        "units/hart" => (7., 1., 0.98),
        // Trees, tufts and flames bend in the wind like everybody else.
        "props/flame" => (1., 116. / 50., 0.96),
        "props/hare" => (4., 1., 0.94),
        "props/sleeper" | "props/herd" => (4., 1.25, 0.961),
        s if s.ends_with("-figure") => (8., 560. / 512., 0.961),
        s if s.ends_with("-tree") => (1., 1. / 1.18, 0.96),
        s if s.ends_with("-tuft") => (1., 58. / 42., 0.96),
        _ => (7., 1.25, 0.961),
    }
}
/// A card is a little larger than the cell so that sway and glow have room.
const CARD_GRID: Vec4 = vec4(1.12, 1.12, -0.06, -0.06);
/// Lays a skeleton into a figure that has one.
fn bend(art: &Art, p: &Puppet, m: &mut PuppetMaterial) -> Option<(String, u32)> {
    let rig = art.rigs.get(&p.sheet).filter(|r| r.poses() as f32 == m.frame.w.abs())?;
    let (shown, bones) = rig.stand(p, if p.face < 0. { -1. } else { 1. });
    (m.frame.x, m.frame.y, m.frame.z, m.bones) = (shown as f32, shown as f32, 1., bones);
    (m.warp.x, m.warp.y) = (0., 0.);
    (m.size.x, m.size.y) = (rig.wide, limb::CELL);
    m.grid = vec4(limb::STEP / rig.wide, limb::STEP / limb::CELL, 0., 0.);
    Some((p.sheet.clone(), shown))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct IsShadow(bool);
impl From<&PuppetMaterial> for IsShadow {
    fn from(m: &PuppetMaterial) -> Self {
        Self(m.glow.w < 0.)
    }
}
#[derive(Asset, TypePath, AsBindGroup, Clone, PartialEq)]
#[bind_group_data(IsShadow)]
pub struct PuppetMaterial {
    #[uniform(0)]
    frame: Vec4,
    #[uniform(0)]
    tint: Vec4,
    #[uniform(0)]
    flash: Vec4,
    #[uniform(0)]
    glow: Vec4,
    #[uniform(0)]
    warp: Vec4,
    /// Size of a mesh square and its first corner, in parts of the cell.
    #[uniform(0)]
    grid: Vec4,
    /// The cell in the pixels of the bones, where the feet are, and how far a shadow leans.
    #[uniform(0)]
    size: Vec4,
    #[uniform(0)]
    bones: limb::Bones,
    #[texture(1)]
    #[sampler(2)]
    sheet: Handle<Image>,
}
impl Material2d for PuppetMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/puppet.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/puppet.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
    fn specialize(_: &Material2dPipeline, d: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, key: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.0
            && let Some(depth) = &mut d.depth_stencil
        {
            // Where a bent body folds over itself, its shadow is still only one shadow deep.
            depth.depth_write_enabled = Some(true);
            depth.depth_compare = Some(CompareFunction::Greater);
        }
        d.vertex.buffers = vec![layout.0.get_layout(&[limb::CORNER.at_shader_location(0), limb::BONE_OF.at_shader_location(1), limb::SHARE.at_shader_location(2)])?];
        Ok(())
    }
}

/// The light of a valley: it multiplies everything painted before it by 0 to 2.
#[derive(Asset, TypePath, AsBindGroup, Clone, PartialEq)]
pub struct LightMaterial {
    #[uniform(0)]
    room: Vec4,
    #[uniform(0)]
    lamps: [Vec4; 16],
    #[uniform(0)]
    hues: [Vec4; 16],
}
impl Material2d for LightMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/light.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
    fn specialize(_: &Material2dPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let twice = BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Src, operation: BlendOperation::Add };
        if let Some(Some(t)) = d.fragment.as_mut().and_then(|f| f.targets.first_mut()) {
            t.blend = Some(BlendState { color: twice, alpha: BlendComponent { src_factor: BlendFactor::Zero, dst_factor: BlendFactor::One, operation: BlendOperation::Add } });
        }
        Ok(())
    }
}
/// The hour and every lamp of a valley: place, reach, strength, colour.
#[derive(Clone, Default)]
pub struct Light {
    pub room: Vec3,
    pub sun: f32,
    pub lamps: Vec<(Vec2, f32, f32, u32)>,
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
fn hue(c: u32) -> Vec3 {
    let l = ink(c).to_linear();
    vec3(l.red, l.green, l.blue)
}

struct Words {
    value: String,
    col: Color,
    font: usize,
    px: f32,
    align: i8,
    tf: Transform,
}
pub struct Canvas<'a> {
    pub art: &'a mut Art,
    pics: Vec<(Sprite, Transform)>,
    words: Vec<Words>,
    /// With the pose of a skeleton, if it has one.
    figures: Vec<(PuppetMaterial, Transform, Option<(String, u32)>)>,
    light: Option<(LightMaterial, Transform)>,
    pub mouse: Vec2,
    pub hot: Option<Cmd>,
    pub tip: Option<(String, String)>,
    /// What the right button does here.
    pub alt: Option<Cmd>,
    /// Moves everything that follows: screen shake, sliding cards.
    pub off: Vec2,
    /// A point that stays where it is while everything around it grows.
    pub lens: (Vec2, f32),
    /// How much of the plane the window shows, 1600 x 900 or more, and window pixels to one of ours.
    view: Vec2,
    dots: f32,
    z: f32,
}
impl<'a> Canvas<'a> {
    pub fn new(art: &'a mut Art, mouse: Vec2, view: Vec2, dots: f32) -> Self {
        Self {
            // Letters are drawn at the size of the screen, in half steps so that resizing stays cheap.
            view, dots: (dots * 2.).ceil().max(2.) / 2., art, mouse, z: 0., hot: None, tip: None, alt: None, off: Vec2::ZERO, lens: (Vec2::ZERO, 1.),
            pics: Vec::with_capacity(420), words: Vec::with_capacity(90), figures: Vec::with_capacity(60), light: None,
        }
    }
    pub fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        (self.mouse.x - x).abs() <= w * 0.5 && (self.mouse.y - y).abs() <= h * 0.5
    }
    pub fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, cmd: Cmd) -> bool {
        let over = self.inside(x, y, w, h);
        if over {
            self.hot = Some(cmd)
        }
        over
    }
    /// Forgets everything under a dialog.
    pub fn cover(&mut self, a: f32) {
        self.hot = None;
        self.tip = None;
        self.alt = None;
        self.rect(800., 450., 5000., 3000., INK, a);
    }
    fn place(&mut self, x: f32, y: f32) -> Transform {
        self.z += 0.25;
        let (eye, k) = self.lens;
        let q = eye + (vec2(x, y) - eye) * k + self.off;
        Transform::from_xyz(q.x - 800., 450. - q.y, self.z).with_scale(Vec3::splat(k))
    }
    fn paint(&mut self, sprite: Sprite, x: f32, y: f32, angle: f32) {
        let tf = self.place(x, y).with_rotation(Quat::from_rotation_z(-angle));
        self.pics.push((sprite, tf));
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        if w > 0. && h > 0. && a > 0. {
            self.paint(Sprite::from_color(ink(c).with_alpha(a), vec2(w, h)), x, y, 0.);
        }
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, w: f32, c: u32, alpha: f32) {
        let mid = (a + b) * 0.5;
        self.paint(Sprite::from_color(ink(c).with_alpha(alpha), vec2(a.distance(b) + w * 0.5, w)), mid.x, mid.y, (b - a).to_angle())
    }
    #[expect(clippy::too_many_arguments)]
    pub fn stamp(&mut self, name: &str, cut: Option<Rect>, x: f32, y: f32, w: f32, h: f32, angle: f32, c: u32, a: f32) {
        if a <= 0. || w <= 0. || h <= 0. {
            return;
        }
        let image = self.art.get(name);
        self.paint(Sprite { image, rect: cut, color: ink(c).with_alpha(a), custom_size: Some(vec2(w, h)), ..default() }, x, y, angle);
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
        self.pic(name, 800., 450. + (h * 0.5 - top * 1.05 - 454.) * k, w * k, h * k, c, 1.);
    }
    fn wide(&self) -> f32 {
        (self.view.x / 1600.).max(self.view.y / 900.).max(1.)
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
    pub fn light(&mut self, l: &Light) {
        let mut m = LightMaterial { room: l.room.extend(l.sun), lamps: [Vec4::ZERO; 16], hues: [Vec4::ZERO; 16] };
        for (i, &(at, reach, power, c)) in l.lamps.iter().take(16).enumerate() {
            m.lamps[i] = vec4(at.x, at.y, reach, power);
            m.hues[i] = hue(c).extend(1.);
        }
        let mut tf = self.place(800., 450.);
        tf.scale = vec3(1600., 900., 1.);
        self.light = Some((m, tf));
    }
    /// The shadow of a cut-out on the ground, away from the light at the upper right.
    #[expect(clippy::too_many_arguments)]
    pub fn cast(&mut self, sheet: &str, poses: f32, pose: u32, flip: bool, feet: f32, x: f32, y: f32, w: f32, h: f32, a: f32) {
        let mut tf = self.place(x, y);
        tf.scale = vec3(w, h, 1.) * self.lens.1;
        let sheet = self.art.get(sheet);
        let m = PuppetMaterial {
            frame: vec4(pose as f32, pose as f32, 1., poses * if flip { -1. } else { 1. }),
            tint: vec4(0., 0., 0., a), flash: Vec4::ZERO, glow: vec4(0., 0., 0., -1.), warp: Vec4::ZERO, grid: CARD_GRID, size: vec4(1., 1., feet, 0.62 * h / w), bones: limb::STILL, sheet,
        };
        self.figures.push((m, tf, None));
    }
    /// The shadow a figure throws on the ground at `y`.
    pub fn shade(&mut self, p: &Puppet, y: f32, a: f32) {
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        self.cast(&p.sheet, count, limb::have(count as u32, p.now), p.face < 0., feet, p.x, y, p.h * aspect, p.h, a);
        let (m, _, body) = self.figures.last_mut().unwrap();
        *body = bend(self.art, p, m);
    }
    /// The middle of a figure's flank on the page, if it has bones.
    pub fn flank(&self, p: &Puppet) -> Option<Vec2> {
        let (_, aspect, feet) = self.art.cut(&p.sheet);
        let at = self.art.rigs.get(&p.sheet)?.flank(p, if p.face < 0. { -1. } else { 1. });
        Some(vec2(p.x + (at.x - 0.5) * p.h * aspect * p.face, p.y + (at.y - feet) * p.h))
    }
    pub fn lit(&mut self, name: &str, x: f32, y: f32, w: f32, h: f32, flip: bool, l: Vec3) {
        let image = self.art.get(name);
        self.paint(Sprite { image, flip_x: flip, color: Color::linear_rgb(l.x, l.y, l.z), custom_size: Some(vec2(w, h)), ..default() }, x, y, 0.);
    }
    /// A speech bubble. Its tail hangs on the left, or on the right when flipped.
    #[expect(clippy::too_many_arguments)]
    pub fn paper(&mut self, x: f32, y: f32, w: f32, h: f32, flip: bool, a: f32) {
        let image = self.art.get("ui/bubble");
        self.paint(Sprite { image, flip_x: flip, color: Color::WHITE.with_alpha(a), custom_size: Some(vec2(w, h)), ..default() }, x, y, 0.);
    }
    pub fn puppet(&mut self, p: &Puppet) {
        if p.fade <= 0. {
            return;
        }
        let (count, aspect, feet) = self.art.cut(&p.sheet);
        let sheet = self.art.get(&p.sheet);
        let turn = Quat::from_rotation_z(-p.lean);
        let mut tf = self.place(p.x, p.y);
        let wide = p.face.abs().max(0.12) / p.squash.max(0.3).sqrt();
        let k = self.lens.1;
        tf.translation += turn * vec3(0., (feet - 0.5) * p.h * p.squash * k, 0.);
        tf.rotation = turn;
        tf.scale = vec3(p.h * aspect * wide * k, p.h * p.squash * k, 1.);
        let rgba = |c: u32, a: f32| {
            let l = ink(c).to_linear();
            vec4(l.red, l.green, l.blue, a)
        };
        let mut m = PuppetMaterial {
            frame: vec4(limb::have(count as u32, p.now) as f32, limb::have(count as u32, p.was) as f32, p.mix.clamp(0., 1.), count * if p.face < 0. { -1. } else { 1. }),
            tint: rgba(p.tint, p.fade.min(1.)) * p.light.extend(1.),
            flash: rgba(p.flash.0, p.flash.1.clamp(0., 1.)),
            glow: rgba(p.glow.0, p.glow.1.clamp(0., 1.)),
            warp: vec4(p.sway, p.breath, p.grey, p.burn), grid: CARD_GRID, size: vec4(1., 1., feet, 0.),
            bones: limb::STILL, sheet,
        };
        let body = bend(self.art, p, &mut m);
        if body.is_some() {
            // Bones carry the lean and the squash, and the feet stay where they are.
            tf = self.place(p.x, p.y);
            tf.translation.y += (feet - 0.5) * p.h * k;
            tf.scale = vec3(p.h * aspect * p.face.abs().max(0.12) * k, p.h * k, 1.);
        }
        self.figures.push((m, tf, body));
    }

    // ---- words

    #[expect(clippy::too_many_arguments)]
    fn text(&mut self, x: f32, y: f32, px: f32, c: u32, a: f32, font: usize, align: i8, v: impl ToString) {
        let k = self.dots;
        let tf = self.place(x.round(), y.round()).with_scale(Vec3::splat(self.lens.1 / k));
        self.words.push(Words { value: v.to_string(), col: ink(c).with_alpha(a), font, px: px * k, align, tf })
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
        let v = v.to_string();
        let start = self.words.len();
        for (dx, dy, col, k) in [(-1.5, 1.5, INK, 0.8), (1.5, 2., INK, 0.8), (0., 0., c, 1.)] {
            self.text(x, y, BASE, col, a * k, 1, 0, &v);
            let w = self.words.last_mut().unwrap();
            w.tf.translation.x += dx;
            w.tf.translation.y -= dy;
        }
        for w in &mut self.words[start..] {
            w.tf.scale *= px / BASE;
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

    /// A dark painted card.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32, lit: bool) {
        self.rect(x + 3., y + 8., w - 8., h - 6., 0x020609, 0.45);
        self.slice("ui/card", CARD, Vec2::splat(190.), (w * 0.24).min(h * 0.3).min(92.), x, y, w, h, if lit { WHITE } else { 0xc9ced0 }, 1.);
    }
    /// A small plain panel for things that appear under the cursor.
    pub fn slab(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x + 2., y + 5., w + 4., h + 4., 0x020609, 0.4);
        self.rect(x, y, w + 3., h + 3., 0x8f7446, 0.95);
        self.rect(x, y, w, h, 0x0d1c25, 0.985);
        self.glyph(Icon::ShadeTop, x, y - h * 0.25, w, h * 0.5, 0x2a4a52, 0.35);
    }
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, gold: bool, c: u32) {
        let name = if gold { "ui/plate-gold" } else { "ui/plate-dark" };
        self.slice(name, PLATE, vec2(230., 0.), 230. * h / PLATE.y, x, y, w, h, c, 1.);
    }
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, cmd: Cmd, gold: bool) -> bool {
        let over = self.hit(x, y, w, h, cmd);
        let y = y - over as i32 as f32 * 2.;
        if over {
            self.glow(x, y, w * 1.25, GOLD, 0.16);
        }
        self.plate(x, y, w, h, gold, if over { WHITE } else { 0xdedad2 });
        let c = match (gold, over) {
            (true, _) => 0x2a1a08,
            (false, true) => WHITE,
            (false, false) => MILK,
        };
        self.cap(x, y - 1., (h * 0.36).clamp(17., 27.), c, label);
        over
    }
    pub fn small(&mut self, x: f32, y: f32, i: Icon, cmd: Cmd, name: &str) {
        let over = self.hit(x, y, 48., 48., cmd);
        self.glyph(Icon::Dot, x, y, 46., 46., INK, if over { 0.95 } else { 0.7 });
        self.glyph(Icon::Halo, x, y, 48., 48., if over { GOLD } else { 0x8f7446 }, 0.9);
        self.glyph(i, x, y, 24., 24., if over { WHITE } else { MILK }, 1.);
        if over {
            self.tip = Some((name.into(), String::new()));
        }
    }
    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, now: f32, lag: f32, c: u32) {
        self.rect(x, y, w + 4., h + 4., 0x04090d, 0.95);
        self.rect(x, y, w, h, 0x26343a, 1.);
        let mut fill = |k: f32, c: u32| {
            let f = w * k.clamp(0., 1.);
            self.rect(x - (w - f) * 0.5, y, f, h, c, 1.);
            self.rect(x - (w - f) * 0.5, y - h * 0.3, f, h * 0.25, WHITE, 0.22);
        };
        fill(lag.max(now), 0xfff0c8);
        fill(now, c);
    }
    /// A square painted icon in a thin gold setting.
    pub fn badge(&mut self, icon: &str, x: f32, y: f32, s: f32, c: u32) {
        self.rect(x, y, s + 4., s + 4., 0x05090d, 1.);
        self.rect(x, y, s + 2., s + 2., blend(0x000000, 0xb48d4c, (c >> 16 & 255) as f32 / 255.), 1.);
        self.pic(&format!("icons/{icon}"), x, y, s, s, c, 1.);
    }
    pub fn key(&mut self, x: f32, y: f32, label: &str) {
        self.glyph(Icon::Dot, x, y, 25., 25., 0x05090d, 0.95);
        self.glyph(Icon::Halo, x, y, 26., 26., 0x8f7446, 1.);
        self.cap(x, y, 14., MILK, label);
    }
    pub fn tooltip(&mut self) {
        let Some((title, body)) = self.tip.take() else { return };
        let lines = wrap(&body, 40);
        let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(title.chars().count() + 3);
        let w = (longest as f32 * 8.7 + 44.).max(120.);
        let h = 42. + lines.len() as f32 * 23. + if lines.is_empty() { 0. } else { 6. };
        let x = self.mouse.x.clamp(w * 0.5 + 12., 1588. - w * 0.5);
        // Over the bottom bar it sits above the action points.
        let y = if self.mouse.y > 750. {
            746. - h * 0.5
        } else if self.mouse.y > h + 60. {
            self.mouse.y - h * 0.5 - 30.
        } else {
            self.mouse.y + h * 0.5 + 34.
        };
        self.slab(x, y, w, h);
        self.cap(x, y - h * 0.5 + 22., 18., GOLD, title);
        for (i, l) in lines.iter().enumerate() {
            self.center(x, y - h * 0.5 + 50. + i as f32 * 23., 17., MILK, l);
        }
    }
}
const PLATE: Vec2 = vec2(1300., 240.);
const CARD: Vec2 = vec2(960., 1440.);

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

#[derive(Component)]
pub struct Stroke(usize);
#[derive(Component)]
pub struct Label(usize);
#[derive(Component)]
pub struct Figure(usize);

type Hung<'w, 's, D, A, B> = Query<'w, 's, D, (Without<A>, Without<B>)>;
#[derive(SystemParam)]
pub struct Painter<'w, 's> {
    commands: Commands<'w, 's>,
    pictures: Hung<'w, 's, (&'static Stroke, &'static mut Sprite, &'static mut Transform, &'static mut Visibility), Label, Figure>,
    letters: Hung<
        'w,
        's,
        (
            &'static Label,
            &'static mut Text2d,
            &'static mut TextColor,
            &'static mut TextFont,
            &'static mut Anchor,
            &'static mut Transform,
            &'static mut Visibility,
        ),
        Stroke,
        Figure,
    >,
    figures: Hung<'w, 's, (&'static Figure, &'static mut MeshMaterial2d<PuppetMaterial>, &'static mut Mesh2d, &'static mut Transform, &'static mut Visibility), Stroke, Label>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<PuppetMaterial>>,
    lights: ResMut<'w, Assets<LightMaterial>>,
    lit: Query<'w, 's, (&'static MeshMaterial2d<LightMaterial>, &'static mut Mesh2d, &'static mut Transform, &'static mut Visibility), (Without<Stroke>, Without<Label>, Without<Figure>)>,
}
impl Painter<'_, '_> {
    pub fn draw(&mut self, page: Canvas) {
        let mut used = 0;
        for (n, mut sprite, mut tf, mut vis) in &mut self.pictures {
            used += 1;
            if let Some((s, t)) = page.pics.get(n.0) {
                // Bevy caches a sprite's sort key, so a new depth has to touch the sprite too.
                if tf.translation.z != t.translation.z {
                    sprite.set_changed();
                }
                tf.set_if_neq(*t);
                sprite.set_if_neq(s.clone());
                vis.set_if_neq(Visibility::Visible);
            } else {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
        for (i, (s, t)) in page.pics.into_iter().enumerate().skip(used) {
            self.commands.spawn((Stroke(i), s, t));
        }
        used = 0;
        for (n, mut mat, mut mesh, mut tf, mut vis) in &mut self.figures {
            used += 1;
            if let Some((m, t, body)) = page.figures.get(n.0) {
                mesh.set_if_neq(Mesh2d(page.art.body(body, &mut self.meshes)));
                if self.materials.get(&mat.0).is_some_and(|old| old != m)
                    && let Some(mut old) = self.materials.get_mut(&mat.0)
                {
                    *old = m.clone();
                }
                if tf.translation.z != t.translation.z {
                    mat.set_changed();
                    mesh.set_changed();
                }
                tf.set_if_neq(*t);
                vis.set_if_neq(Visibility::Visible);
            } else {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
        for (i, (m, t, body)) in page.figures.into_iter().enumerate().skip(used) {
            let mat = self.materials.add(m);
            self.commands.spawn((Figure(i), Mesh2d(page.art.body(&body, &mut self.meshes)), MeshMaterial2d(mat), t));
        }
        match (self.lit.single_mut(), page.light) {
            (Ok((mat, mut mesh, mut tf, mut vis)), Some((m, t))) => {
                if let Some(mut old) = self.lights.get_mut(&mat.0) {
                    *old = m;
                }
                mesh.set_changed();
                *tf = t;
                *vis = Visibility::Visible;
            }
            (Ok((.., mut vis)), None) => *vis = Visibility::Hidden,
            (Err(_), Some((m, t))) => {
                let mat = self.lights.add(m);
                self.commands.spawn((Mesh2d(page.art.quad.clone()), MeshMaterial2d(mat), t));
            }
            _ => {}
        }
        let fonts = &page.art.fonts;
        let to_font = |s: &Words| TextFont { font: fonts[s.font].clone().into(), font_size: FontSize::Px(s.px), ..default() };
        let anchor = |s: &Words| Anchor(vec2(s.align as f32 * 0.5, 0.));
        used = 0;
        for (n, mut txt, mut col, mut font, mut a, mut tf, mut vis) in &mut self.letters {
            used += 1;
            if let Some(v) = page.words.get(n.0) {
                if txt.0 != v.value {
                    txt.0.clone_from(&v.value);
                    // Bevy can miss a changed text after a frame with no visible labels.
                    if *vis == Visibility::Hidden {
                        font.set_changed();
                    }
                }
                col.set_if_neq(TextColor(v.col));
                font.set_if_neq(to_font(v));
                tf.set_if_neq(v.tf);
                a.set_if_neq(anchor(v));
                vis.set_if_neq(Visibility::Visible);
            } else {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
        for (i, v) in page.words.iter().enumerate().skip(used) {
            self.commands.spawn((
                Label(i), Text2d::new(v.value.clone()), to_font(v), anchor(v), v.tf, TextColor(v.col),
                TextLayout::new(Justify::Center, LineBreak::NoWrap),
            ));
        }
    }
}

/// Loads what every page needs and draws the two hex stencils.
pub fn setup(mut commands: Commands, server: Res<AssetServer>, mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>) {
    // The engine's own reader registers before this, and the last one in wins.
    server.register_loader(Painting);
    let root = crate::assets();
    let sheets = ["units", "folk"].into_iter()
        .flat_map(|d| std::fs::read_dir(root.join(d)).into_iter().flatten().flatten().map(move |e| (d, e)))
        .filter_map(|(d, e)| {
            // The first bytes of a PNG hold its size.
            let mut head = [0; 24];
            std::io::Read::read_exact(&mut std::fs::File::open(e.path()).ok()?, &mut head).ok()?;
            let size = |i: usize| u32::from_be_bytes(head[i..i + 4].try_into().unwrap()) as f32;
            Some((format!("{d}/{}", e.path().file_stem()?.to_str()?), size(16) / size(20)))
        })
        .collect();
    let mut art = Art {
        fonts: ["Lato-Bold", "Lato-Heavy", "NotoSerifDisplay-Bold"].map(|s| server.load(format!("fonts/{s}.ttf"))),
        images: default(),
        sheets,
        quad: meshes.add(Rectangle::new(1., 1.)),
        card: meshes.add(limb::quad()),
        rigs: std::fs::read(root.join("rig/figures.bin")).ok().and_then(|f| limb::load(&f)).unwrap_or_default(),
        server: server.clone(),
    };
    // Hexes by the band they fill, in texels from the edge.
    for (name, from, to) in [("gen/hex", 3., 999.), ("gen/ring", 1., 8.), ("gen/grid", -2., 2.2)] {
        art.images.insert(name.into(), images.add(stencil(256, 197, |p| {
            // Undo the tilt of the board, then measure to the nearest of the six sides.
            let p = p * vec2(1., 2. / 3f32.sqrt());
            let d = (0..3).map(|i| (Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3).dot(p)).abs()).fold(0., f32::max);
            let edge = (0.5 - d) * 256.;
            ((edge - from) / 1.6).clamp(0., 1.) * ((to - edge) / 1.6).clamp(0., 1.)
        })));
    }
    let far = |p: Vec2, i: usize| (0.5 - Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3).dot(p * vec2(1., 2. / 3f32.sqrt()))) * 126.;
    let rim = move |p: Vec2| (0..6).map(|i| far(p, i)).fold(999., f32::min);
    art.images.insert("gen/groove".into(), images.add(stencil(256, 197, move |p| ((2.6 - rim(p)) / 1.4).clamp(0., 1.) * (rim(p) / 0.3 + 0.6).clamp(0., 1.))));
    art.images.insert("gen/soft".into(), images.add(stencil(256, 197, move |p| (rim(p) / 0.8).clamp(0., 1.) * (-rim(p).max(0.) / 11.).exp())));
    for i in 0..6 {
        let side = move |p: Vec2| (rim(p) / 0.8 + 0.5).clamp(0., 1.) * ((3.4 - far(p, i)).clamp(0., 1.) + 0.55 * (-far(p, i).max(0.) / 7.).exp()).min(1.);
        art.images.insert(format!("gen/side{i}"), images.add(stencil(256, 197, side)));
    }
    // Light falls off softly; blending happens in linear space, so the tail has to be long.
    let glow = stencil(192, 192, |p| (1. - p.length() * 2.).max(0.).powf(2.6));
    art.images.insert("gen/glow".into(), images.add(glow));
    for dir in ["icons", "ui", "props"] {
        for e in std::fs::read_dir(root.join(dir)).into_iter().flatten().flatten() {
            if let Some(n) = e.path().file_stem().and_then(|n| n.to_str()) {
                art.get(&format!("{dir}/{n}"));
            }
        }
    }
    commands.insert_resource(art);
    let mut lens = OrthographicProjection::default_2d();
    lens.scaling_mode = bevy::camera::ScalingMode::AutoMin { min_width: 1600., min_height: 900. };
    commands.spawn((Camera2d, Projection::Orthographic(lens), Msaa::Off));
}
/// A white picture whose alpha is a function of the place, from -0.5 to 0.5 each way.
fn stencil(w: u32, h: u32, alpha: impl Fn(Vec2) -> f32) -> Image {
    let at = |x: u32, y: u32| vec2((x as f32 + 0.5) / w as f32 - 0.5, (y as f32 + 0.5) / h as f32 - 0.5);
    let data = (0..h).flat_map(|y| (0..w).map(move |x| at(x, y))).flat_map(|p| [255, 255, 255, (alpha(p) * 255.) as u8]).collect();
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
}

/// Reads a painting and gives it smaller copies of itself, so that figures stay crisp and never shimmer.
/// All of it away from the picture on screen: a valley needs thirty of them at once.
#[derive(TypePath)]
struct Painting;
impl AssetLoader for Painting {
    type Asset = Image;
    type Settings = ();
    type Error = BevyError;
    async fn load(&self, reader: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Image> {
        let mut file = vec![];
        reader.read_to_end(&mut file).await?;
        // The copy in main memory is of no use once the GPU has it.
        let mut image = Image::from_buffer(&file, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD)?;
        let (mut w, mut h) = (image.width() as usize, image.height() as usize);
        if let Some(bytes) = image.data.as_mut().filter(|b| b.len() == w * h * 4) {
            while w >= 32 && h >= 32 {
                let at = bytes.len() - w * h * 4;
                let small = shrink(&bytes[at..], w, h);
                bytes.extend(small);
                (w, h) = (w / 2, h / 2);
                image.texture_descriptor.mip_level_count += 1;
            }
        }
        Ok(image)
    }
    fn extensions(&self) -> &[&str] {
        &["png"]
    }
}
/// Halves an RGBA picture. Clear pixels lend no colour, so cut-outs get no dark fringe.
fn shrink(from: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (nw, nh) = (w / 2, h / 2);
    let mut out = Vec::with_capacity(nw * nh * 4);
    for y in 0..nh {
        for x in 0..nw {
            let k = (y * 2 * w + x * 2) * 4;
            let four = [k, k + 4, k + w * 4, k + w * 4 + 4];
            let a: u32 = four.iter().map(|&i| from[i + 3] as u32).sum();
            for c in 0..3 {
                let sum: u32 = four.iter().map(|&i| (from[i + c] as u32).pow(2) * from[i + 3] as u32).sum();
                out.push(if a == 0 { 0 } else { (sum / a).isqrt() as u8 });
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
    assert_eq!(shrink(&p, 2, 2), [200, 100, 50, 63]);
}
#[test]
fn words_wrap_without_losing_any() {
    let v = "The first hunter to hit you is stunned.";
    let lines = wrap(v, 16);
    assert!(lines.iter().all(|l| l.len() <= 16));
    assert_eq!(lines.join(" "), v);
}
