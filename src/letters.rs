//! Words become glyphs on a sheet of their own, drawn at the size of the screen so that they are never scaled.
use crate::kit::*;
use std::{collections::HashMap, rc::Rc};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
    shape::ShapeContext,
    zeno::{Format, Vector},
};

pub const SHEET: usize = 2048;
/// Glyphs stand at quarters of a pixel, whole ones would make the spacing uneven.
const STEPS: f32 = 4.;

/// A line of words at one size, in pixels of the screen.
pub struct Line {
    pub wide: f32,
    /// From the middle of the line down to its foot.
    pub foot: f32,
    pub glyphs: Vec<(u16, f32, f32)>,
}
#[derive(Clone, Copy)]
pub struct Glyph {
    pub page: usize,
    /// Its place on the sheet, in texels.
    pub cut: Rect,
    /// From the pen to its upper left corner.
    pub at: Vec2,
}
/// A piece of a sheet that has changed: sheet, corner, size, coverage.
pub struct Patch {
    pub page: usize,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub ink: Vec<u8>,
}

pub struct Letters {
    fonts: [Vec<u8>; 3],
    shape: ShapeContext,
    scale: ScaleContext,
    lines: HashMap<(usize, u32), HashMap<String, Rc<Line>>>,
    glyphs: HashMap<(usize, u32, u16, u8), Option<Glyph>>,
    /// Where the next glyph goes, and how high this row is.
    pen: (usize, usize, usize, usize),
    pub patches: Vec<Patch>,
}
impl Letters {
    pub fn new(fonts: [Vec<u8>; 3]) -> Self {
        Self { fonts, shape: ShapeContext::new(), scale: ScaleContext::new(), lines: default(), glyphs: default(), pen: (0, 1, 1, 0), patches: vec![] }
    }
    /// Between two frames: forgets everything once a second sheet is full, as when the window has changed its size often.
    pub fn tidy(&mut self) {
        if self.pen.0 > 1 {
            self.lines.clear();
            self.glyphs.clear();
            self.pen = (0, 1, 1, 0);
        }
        if self.lines.values().map(HashMap::len).sum::<usize>() > 3000 {
            self.lines.clear();
        }
    }
    pub fn line(&mut self, font: usize, px: f32, text: &str) -> Rc<Line> {
        let kept = self.lines.entry((font, px.to_bits())).or_default();
        if let Some(l) = kept.get(text) {
            return l.clone();
        }
        let mut line = Line { wide: 0., foot: 0., glyphs: vec![] };
        if let Some(face) = FontRef::from_index(&self.fonts[font], 0) {
            let mut s = self.shape.builder(face).size(px).build();
            let m = s.metrics();
            line.foot = (m.ascent - m.descent) * 0.5;
            s.add_str(text);
            s.shape_with(|c| {
                for g in c.glyphs {
                    line.glyphs.push((g.id, line.wide + g.x, g.y));
                    line.wide += g.advance;
                }
            });
        }
        let line = Rc::new(line);
        kept.insert(text.into(), line.clone());
        line
    }
    /// The glyph for a pen that stands `part` of a pixel to the right. None for a blank.
    pub fn glyph(&mut self, font: usize, px: f32, id: u16, part: f32) -> Option<Glyph> {
        let step = (part * STEPS) as u8;
        let key = (font, px.to_bits(), id, step);
        if let Some(g) = self.glyphs.get(&key) {
            return *g;
        }
        let made = FontRef::from_index(&self.fonts[font], 0).and_then(|face| {
            let mut scaler = self.scale.builder(face).size(px).hint(false).build();
            Render::new(&[Source::Outline]).format(Format::Alpha).offset(Vector::new(step as f32 / STEPS, 0.)).render(&mut scaler, id)
        });
        let made = made.filter(|i| i.placement.width > 0 && i.placement.height > 0 && (i.placement.width.max(i.placement.height) as usize) < SHEET - 2).map(|i| {
            let (w, h) = (i.placement.width as usize, i.placement.height as usize);
            let (mut page, mut x, mut y, mut row) = self.pen;
            if x + w + 1 > SHEET {
                (x, y, row) = (1, y + row + 1, 0);
            }
            if y + h + 1 > SHEET {
                (page, x, y, row) = (page + 1, 1, 1, 0);
            }
            self.pen = (page, x + w + 1, y, row.max(h));
            // With a clear border, so that a scaled glyph never meets what stood here before.
            let mut ink = vec![0; (w + 2) * (h + 2)];
            for j in 0..h {
                ink[(j + 1) * (w + 2) + 1..][..w].copy_from_slice(&i.data[j * w..][..w]);
            }
            self.patches.push(Patch { page, x: x as u32 - 1, y: y as u32 - 1, w: w as u32 + 2, h: h as u32 + 2, ink });
            Glyph { page, cut: Rect::new(x as f32, y as f32, (x + w) as f32, (y + h) as f32), at: vec2(i.placement.left as f32, -i.placement.top as f32) }
        });
        self.glyphs.insert(key, made);
        made
    }
    /// The nearest quarter a glyph can stand at: whole pixel and rest.
    pub fn stand(x: f32) -> (f32, f32) {
        let x = (x * STEPS).round() / STEPS;
        (x.floor(), x - x.floor())
    }
}

#[test]
fn words_have_a_size_and_glyphs_have_ink() {
    let font = |n: &str| std::fs::read(crate::assets().join(format!("fonts/{n}.ttf"))).unwrap();
    let mut l = Letters::new([font("Lato-Bold"), font("Lato-Heavy"), font("NotoSerifDisplay-Bold")]);
    let (short, long) = (l.line(0, 20., "AV"), l.line(0, 20., "AVAV"));
    assert!(long.wide > short.wide && short.foot > 4. && short.foot < 10., "{} {} {}", short.wide, long.wide, short.foot);
    // Pairs move closer together: the fonts are shaped, not only lined up.
    assert!(l.line(0, 20., "AV").wide < l.line(0, 20., "A").wide + l.line(0, 20., "V").wide);
    let id = short.glyphs[0].0;
    let g = l.glyph(0, 20., id, 0.).unwrap();
    assert!(g.cut.width() > 8. && g.at.y < 0. && l.patches.len() == 1 && l.patches[0].ink.iter().any(|&a| a > 200));
    let blank = l.line(0, 20., " ").glyphs[0].0;
    assert!(l.glyph(0, 20., blank, 0.).is_none());
}
