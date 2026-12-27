//! Plays the game without an engine and paints what it asks for, slowly and exactly. The engine's picture has to look the same.
//! snap <folder> [wide=1600] <step>...   steps: Return Space Escape Tab b e h z x c 1..7, wait=1.5, to=x,y, click, rclick, down, up (the button stays down between them), hold=1.2, look=1, snap=name,
//!   live=1 (from here on a second takes a second, and every painting that came too late is named with the frames it was missing in)
//!   bot=3 (a careful player at the mouse until it has decided so many things: turns, doors, parts. The last one has just begun: wait to see it)
//!   monkey=7,60 (a minute of random hands from seed 7, and how long the game thinks about a frame)
//! Every frame's hands go to <folder>/tape as well: the engine plays the same evening with -NightsTape=<folder>/tape.
//! The save is $XDG_DATA_HOME/dipkok/nights-16.json, as in the game.
use nights::{bridge::*, kit::*, paint::{Corner, Layer, Piece}};
use std::collections::HashMap;

struct Tex {
    copies: Vec<(usize, usize, Vec<u8>)>,
}
impl Tex {
    /// Straight colour in linear light, between the two copies whose texels are nearest to the screen's pixels in size.
    fn at(&self, u: f32, v: f32, level: f32) -> [f32; 4] {
        let (a, k) = (self.of(u, v, level as usize), level.fract());
        if k == 0. { return a }
        let b = self.of(u, v, level as usize + 1);
        std::array::from_fn(|i| mix(a[i], b[i], k))
    }
    fn of(&self, u: f32, v: f32, level: usize) -> [f32; 4] {
        let (w, h, px) = &self.copies[level.min(self.copies.len() - 1)];
        let (x, y) = (u * *w as f32 - 0.5, v * *h as f32 - 0.5);
        let (i, j, fx, fy) = (x.floor(), y.floor(), x - x.floor(), y - y.floor());
        let mut c = [0.; 4];
        for (di, dj, k) in [(0., 0., (1. - fx) * (1. - fy)), (1., 0., fx * (1. - fy)), (0., 1., (1. - fx) * fy), (1., 1., fx * fy)] {
            let o = ((j + dj).clamp(0., *h as f32 - 1.) as usize * w + (i + di).clamp(0., *w as f32 - 1.) as usize) * 4;
            for n in 0..3 { c[n] += linear(px[o + n]) * k }
            c[3] += px[o + 3] as f32 / 255. * k;
        }
        c
    }
}
fn linear(v: u8) -> f32 {
    static T: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
    T.get_or_init(|| std::array::from_fn(|i| { let v = i as f32 / 255.; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }))[v as usize]
}
fn step(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
/// engine/Shaders/Figure.ush in Rust.
fn body(t: &Tex, p: &Piece, u: f32, v: f32, level: f32) -> [f32; 4] {
    let (n, f) = (p.coat.frame[3].abs(), &p.coat.frame);
    let cell = |u: f32, v: f32, pose: f32| -> [f32; 4] {
        if !(0. ..=1.).contains(&u) || !(0. ..=1.).contains(&v) { return [0.; 4] }
        let c = t.at((pose + u.clamp(0.004, 0.996)) / n, v.clamp(0.004, 0.996), level);
        [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]]
    };
    let (a, b) = (cell(u, v, f[1]), if f[2] > 0. { cell(u, v, f[0]) } else { [0.; 4] });
    std::array::from_fn(|i| mix(a[i], b[i], f[2]))
}
fn cloud(x: f32, y: f32) -> f32 {
    let hash = |x: f32, y: f32| ((x * 127.1 + y * 311.7).sin() * 43758.547).rem_euclid(1.);
    let (i, j) = (x.floor(), y.floor());
    let (a, b) = (step(0., 1., x - i), step(0., 1., y - j));
    mix(mix(hash(i, j), hash(i + 1., j), a), mix(hash(i, j + 1.), hash(i + 1., j + 1.), a), b)
}
/// `one` pixel of the screen, in parts of the cell.
fn figure(t: &Tex, p: &Piece, mut u: f32, mut v: f32, tint: [f32; 4], level: f32, one: [f32; 2]) -> [f32; 4] {
    let (warp, flash, glow) = (&p.coat.warp, &p.coat.flash, &p.coat.glow);
    if p.kind == Layer::Shadow {
        let soft = 0.006 + 0.02 * (warp[0] - v).max(0.);
        let mut a = body(t, p, u, v, level)[3] * 0.28;
        for i in 0..6 { a += body(t, p, u + soft * (i as f32 * 1.047).cos(), v + soft * (i as f32 * 1.047).sin(), level)[3] * 0.12 }
        return [0., 0., 0., a * tint[3]];
    }
    let up = (0.96 - v).clamp(0., 1.);
    u += warp[0] * up * up;
    v = 0.96 - (0.96 - v) * (1. - warp[1] * step(0., 0.5, up));
    let c = body(t, p, u, v, level);
    let mut rgb: [f32; 3] = std::array::from_fn(|i| c[i] / c[3].max(0.001));
    let luma = rgb[0] * 0.3 + rgb[1] * 0.59 + rgb[2] * 0.11;
    // As in Figure.ush: a glow keeps the shape.
    let lit = 0.1 + 2. * luma.clamp(0., 1.).sqrt();
    let away = body(t, p, u + (one[0] * 2.).min(0.011) * p.coat.frame[3].signum(), v - (one[1] * 2.).min(0.013), level)[3];
    for i in 0..3 {
        rgb[i] = mix(rgb[i], luma * [0.72, 0.8, 0.95][i], warp[2]) * tint[i];
        rgb[i] += [1., 0.8, 0.5][i] * (c[3] - away).clamp(0., 1.) * 0.3 * tint[i];
        rgb[i] = mix(rgb[i], flash[i] * lit, flash[3]);
    }
    // The dead burn away.
    let left = if warp[3] <= 0. { 1. } else {
        let (ash, burn) = (cloud(u * 11., v * 9.) * 0.7 + cloud(u * 31., v * 31.) * 0.3 + (1. - v) * 0.12, warp[3] * 1.25);
        let left = step(burn - 0.12, burn - 0.06, ash);
        for i in 0..3 { rgb[i] = mix(rgb[i], [1.6, 0.62, 0.16][i], left * (1. - step(burn, burn + 0.1, ash))) }
        left
    };
    let mut a = c[3] * left;
    if glow[3] > 0. {
        let halo = (0..12).map(|i| {
            let (turn, big) = (i as f32 * 0.5236, i % 2 == 0);
            let far = if big { 3.2 } else { 1.8 };
            body(t, p, u + turn.cos() * one[0] * far, v + turn.sin() * one[1] * far, level)[3] * if big { 0.6 } else { 1. }
        }).fold(0., f32::max);
        let edge = halo * (1. - a) * glow[3] * left;
        for i in 0..3 { rgb[i] = mix(rgb[i], glow[i], edge / (a + edge).max(0.001)) }
        a += edge;
    }
    [rgb[0], rgb[1], rgb[2], a * tint[3]]
}

/// Milliseconds this thread has worked. What others do on the same machine doesn't count.
fn worked() -> f64 {
    unsafe extern "C" { fn clock_gettime(clock: i32, time: *mut [i64; 2]) -> i32; }
    let mut t = [0; 2];
    // CLOCK_THREAD_CPUTIME_ID
    unsafe { clock_gettime(3, &mut t) };
    t[0] as f64 * 1e3 + t[1] as f64 / 1e6
}
struct Stage {
    n: *mut Nights,
    page: Page,
    tex: HashMap<u32, Tex>,
    wide: usize,
    hands: Input,
    folder: String,
    tape: Vec<u8>,
    snaps: u32,
    /// Milliseconds the game thought about the last frame, without the painting here.
    took: f32,
    live: bool,
    /// Paintings the page wanted before they had been read, and for how many frames.
    late: HashMap<u32, u32>,
}
impl Stage {
    fn tick(&mut self) {
        self.hands.size = [self.wide as f32, self.wide as f32 * 0.5625];
        self.hands.focused = true;
        self.hands.dt = 1. / 60.;
        self.tape.extend(bytes(self.hands));
        self.tick_on();
        if self.live { self.miss() }
    }
    fn tick_on(&mut self) {
        let (t, w) = (std::time::Instant::now(), worked());
        unsafe { nights_frame(self.n, &self.hands, &mut self.page) };
        self.took = (worked() - w) as f32;
        if self.live { std::thread::sleep(std::time::Duration::from_micros(16667).saturating_sub(t.elapsed())) }
        (self.hands.hit, self.hands.left_hit, self.hands.right_hit) = (0, false, false);
        let mut p = Picture { what: What::Gone, id: 0, name: std::ptr::null(), x: 0, y: 0, w: 0, h: 0, copies: 0, bytes: std::ptr::null() };
        while unsafe { nights_picture(self.n, &mut p) } {
            let read = |len: usize, at: usize| unsafe { std::slice::from_raw_parts(p.bytes.add(at), len) };
            match p.what {
                What::Gone => { self.tex.remove(&p.id); }
                What::New => {
                    let (mut w, mut h, mut at, mut copies) = (p.w as usize, p.h as usize, 0, vec![]);
                    for _ in 0..p.copies { copies.push((w, h, read(w * h * 4, at).to_vec())); at += w * h * 4; (w, h) = (w / 2, h / 2) }
                    self.tex.insert(p.id, Tex { copies });
                    if let Some(n) = self.late.remove(&p.id) { println!("late: {} for {n} frames", unsafe { std::ffi::CStr::from_ptr(p.name) }.to_string_lossy()) }
                }
                What::Patch => {
                    let (w, _, to) = &mut self.tex.get_mut(&p.id).expect("a patch for a sheet that is there").copies[0];
                    for j in 0..p.h as usize {
                        let o = ((p.y as usize + j) * *w + p.x as usize) * 4;
                        to[o..o + p.w as usize * 4].copy_from_slice(read(p.w as usize * 4, j * p.w as usize * 4));
                    }
                }
            }
        }
    }
    /// Counts what the page shows without having it.
    fn miss(&mut self) {
        let pieces = unsafe { std::slice::from_raw_parts(self.page.pieces, self.page.piece_count as usize) };
        let mut ids: Vec<u32> = pieces.iter().map(|p| p.image).filter(|i| !self.tex.contains_key(i)).collect();
        ids.sort();
        ids.dedup();
        for i in ids { *self.late.entry(i).or_default() += 1 }
    }
    fn snap(&mut self, name: &str) {
        // Whatever is still being read belongs in the picture.
        self.hands.dt = 0.;
        for i in 0..500 {
            std::thread::sleep(std::time::Duration::from_millis(12));
            self.tick_on();
            let pieces = unsafe { std::slice::from_raw_parts(self.page.pieces, self.page.piece_count as usize) };
            if i > 8 && pieces.iter().all(|p| self.tex.contains_key(&p.image)) { break }
        }
        // On the tape a frame of less than no time asks for a picture.
        self.tape.extend(bytes(Input { dt: -1., hit: self.snaps, ..self.hands }));
        self.snaps += 1;
        let (w, h) = (self.wide, self.wide * 9 / 16);
        let k = w as f32 / 1600.;
        let slice = |p: *const Corner, n| unsafe { std::slice::from_raw_parts(p, n as usize) };
        let corners = slice(self.page.corners, self.page.corner_count);
        let faces = unsafe { std::slice::from_raw_parts(self.page.faces, self.page.face_count as usize) };
        let pieces = unsafe { std::slice::from_raw_parts(self.page.pieces, self.page.piece_count as usize) };
        println!("{name}: {} pieces, {} corners, {} faces", pieces.len(), corners.len(), faces.len() / 3);
        let mut out = vec![[0f32; 3]; w * h];
        let rows = h.div_ceil(12);
        std::thread::scope(|s| for (strip, out) in out.chunks_mut(rows * w).enumerate() {
            let tex = &self.tex;
            s.spawn(move || {
                let y0 = strip * rows;
                let lines = out.len() / w;
                for p in pieces {
                    let Some(t) = tex.get(&p.image) else { continue };
                    for f in faces[p.first as usize..(p.first + p.count) as usize].chunks(3) {
                        let c = [0, 1, 2].map(|i| corners[f[i] as usize]);
                        let q = c.map(|c| [c.at[0] * k, c.at[1] * k]);
                        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
                        if area.abs() < 1e-6 { continue }
                        let (lo, hi) = ([0, 1].map(|i| q.iter().map(|q| q[i]).fold(f32::MAX, f32::min)), [0, 1].map(|i| q.iter().map(|q| q[i]).fold(f32::MIN, f32::max)));
                        let (ya, yb) = ((lo[1].floor().max(y0 as f32)) as usize, (hi[1].ceil().min((y0 + lines) as f32)).max(0.) as usize);
                        let t0 = &t.copies[0];
                        let texels = ((c[1].uv[0] - c[0].uv[0]) * (c[2].uv[1] - c[0].uv[1]) - (c[2].uv[0] - c[0].uv[0]) * (c[1].uv[1] - c[0].uv[1])).abs() * (t0.0 * t0.1) as f32 / if matches!(p.kind, Layer::Picture | Layer::Deep) { 1. } else { p.coat.frame[3].abs().max(1.) };
                        let level = ((texels / area.abs()).log2() / 2.).clamp(0., t.copies.len() as f32 - 1.);
                        // How the corners of the cell lie on the screen says how much of it one pixel covers.
                        let one = [0, 1].map(|n| {
                            let (a, b) = (c[1].uv[n] - c[0].uv[n], c[2].uv[n] - c[0].uv[n]);
                            ((a * (q[2][1] - q[0][1]) - b * (q[1][1] - q[0][1])) / area).hypot((b * (q[1][0] - q[0][0]) - a * (q[2][0] - q[0][0])) / area).min(0.01)
                        });
                        for y in ya..yb {
                            for x in lo[0].floor().max(0.) as usize..hi[0].ceil().clamp(0., w as f32) as usize {
                                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                                let e = |a: usize, b: usize| ((q[b][0] - q[a][0]) * (py - q[a][1]) - (q[b][1] - q[a][1]) * (px - q[a][0])) / area;
                                let s = [e(1, 2), e(2, 0), e(0, 1)];
                                // A pixel on the seam of two faces belongs to one of them.
                                if s.iter().any(|&v| v < 0.) || s.iter().enumerate().any(|(i, &v)| v == 0. && { let (a, b) = ((i + 1) % 3, (i + 2) % 3); let d = [(q[b][0] - q[a][0]) * area.signum(), (q[b][1] - q[a][1]) * area.signum()]; !(d[1] < 0. || d[1] == 0. && d[0] > 0.) }) { continue }
                                let of = |g: &dyn Fn(&Corner) -> f32| s[0] * g(&c[0]) + s[1] * g(&c[1]) + s[2] * g(&c[2]);
                                let col: [f32; 4] = std::array::from_fn(|i| of(&|c| c.col[i]));
                                let to = &mut out[(y - y0) * w + x];
                                if matches!(p.kind, Layer::Water | Layer::Air) { continue }
                                if p.kind == Layer::Light { for i in 0..3 { to[i] = (to[i] * col[i]).min(1.) } continue }
                                let (u, v) = (of(&|c| c.uv[0]), of(&|c| c.uv[1]));
                                let c = if matches!(p.kind, Layer::Picture | Layer::Deep) { let t = t.at(u, v, level); std::array::from_fn(|i| t[i] * col[i]) } else { figure(t, p, u, v, col, level, one) };
                                for i in 0..3 { to[i] = mix(to[i], c[i], c[3].min(1.)).clamp(0., 1.) }
                            }
                        }
                    }
                }
            });
        });
        let srgb = |v: f32| ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }) * 255. + 0.5) as u8;
        let bytes: Vec<u8> = out.iter().flat_map(|c| c.map(srgb)).collect();
        let mut e = png::Encoder::new(std::fs::File::create(format!("{}/{name}.png", self.folder)).unwrap(), w as u32, h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_compression(png::Compression::Fast);
        e.write_header().unwrap().write_image_data(&bytes).unwrap();
    }
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.).ceil() as usize { self.tick() }
    }
}
fn bytes(hands: Input) -> [u8; 32] { unsafe { std::mem::transmute(hands) } }
fn main() {
    use KeyCode::*;
    let mut a = std::env::args().skip(1);
    let folder = a.next().expect("a folder for the pictures");
    let mut s = Stage { n: unsafe { nights_open(std::ptr::null()) }, page: unsafe { std::mem::zeroed() }, tex: HashMap::new(), wide: 1600, hands: Input { mouse: [-9999.; 2], ..Default::default() }, folder, tape: vec![], snaps: 0, took: 0., live: false, late: HashMap::new() };
    for step in a {
        let (what, v) = step.split_once('=').unwrap_or((&step, ""));
        let key = [("Return", Enter), ("Space", Space), ("Escape", Escape), ("b", KeyB), ("c", KeyC), ("e", KeyE), ("h", KeyH), ("x", KeyX), ("z", KeyZ), ("1", Digit1), ("2", Digit2), ("3", Digit3), ("4", Digit4), ("5", Digit5), ("6", Digit6), ("7", Digit7), ("Tab", Tab)].into_iter().find(|k| k.0 == what);
        match what {
            _ if key.is_some() => s.hands.hit = 1 << key.unwrap().1 as u32,
            "wide" => s.wide = v.parse().unwrap(),
            "wait" => { s.run(v.parse().unwrap()); continue }
            "to" => { let (x, y) = v.split_once(',').unwrap(); s.hands.mouse = [x, y].map(|v| v.parse::<f32>().unwrap() * s.wide as f32 / 1600.) }
            "click" => s.hands.left_hit = true,
            "rclick" => s.hands.right_hit = true,
            "down" => (s.hands.left, s.hands.left_hit) = (true, true),
            "up" => s.hands.left = false,
            "hold" => { s.hands.left = true; s.run(v.parse().unwrap()); s.hands.left = false }
            "live" => { s.live = v == "1"; continue }
            "bot" => {
                for _ in 0..v.parse::<usize>().unwrap() {
                    while !unsafe { &mut *s.n }.careful(&mut s.hands) { s.tick() }
                    s.tick();
                }
                continue
            }
            "look" => s.hands.look = v == "1",
            "monkey" => {
                let (seed, seconds) = v.split_once(',').unwrap();
                let (mut dice, mut took) = (nights_rules::Dice(seed.parse().unwrap()), vec![]);
                for i in 0..seconds.parse::<usize>().unwrap() * 60 {
                    if i % 9 == 0 {
                        s.hands.mouse = [dice.pick(1600), dice.pick(900)].map(|v| v as f32 * s.wide as f32 / 1600.);
                        s.hands.left_hit = dice.pick(2) == 0;
                        s.hands.right_hit = dice.pick(12) == 0;
                        s.hands.left = dice.pick(4) == 0;
                        s.hands.look = dice.pick(8) == 0;
                        // Every key but full screen.
                        if dice.pick(3) == 0 { s.hands.hit = 1 << [dice.pick(17), Tab as usize][dice.pick(8) / 7] }
                    }
                    s.tick();
                    took.push(s.took);
                }
                took.sort_by(f32::total_cmp);
                println!("monkey {seed}: half under {:.2} ms, 99 of 100 under {:.2} ms, worst {:.1} ms", took[took.len() / 2], took[took.len() * 99 / 100], took[took.len() - 1]);
                (s.hands.left, s.hands.look) = (false, false);
                continue
            }
            "snap" => { s.snap(v); continue }
            _ => panic!("what is {step}?"),
        }
        s.run(0.1);
    }
    std::fs::write(format!("{}/tape", s.folder), &s.tape).unwrap();
    unsafe { nights_close(s.n) };
}
