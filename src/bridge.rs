//! The door between the game and its engine, in plain C. engine/Source/FortyNights/Nights.h says the same in the engine's words.
//! Everything a call hands out stays valid until the next `nights_frame`. One thread only.
use crate::{film, game::{self, Game}, hand::Hand, kit::Input, paint::{Art, Corner, Painting, Piece, Sheet}, solid::{Bone, Set, Solid}, sound::{self, Ear, Once}};
use std::ffi::{CStr, CString, c_char};

pub struct Nights {
    game: Game,
    art: Art,
    ear: Ear,
    sheet: Sheet,
    painting: Option<Painting>,
    patch: Vec<u8>,
    pub loops: Vec<Bed>,
    once: Vec<Call>,
    /// The words the engine still reads.
    names: Vec<CString>,
    hand: Hand,
}
impl Nights {
    /// Careful hands take the mouse for the next frame. True when they click something that counts: a turn, a door, a part.
    pub fn careful(&mut self, hands: &mut Input) -> bool {
        self.hand.play(&self.game, hands)
    }
}

#[repr(C)]
pub struct Page {
    pub corners: *const Corner,
    pub corner_count: u32,
    pub faces: *const u32,
    pub face_count: u32,
    pub pieces: *const Piece,
    pub piece_count: u32,
    /// Something that plays on: music, air.
    pub loops: *const Bed,
    pub loop_count: u32,
    /// Something that sounds once, now.
    pub calls: *const Call,
    pub call_count: u32,
    /// The scene behind the page: its bodies and their bones.
    pub solids: *const Solid,
    pub solid_count: u32,
    /// Those in the studio, whose picture the page shows.
    pub cast_count: u32,
    pub casts: *const Solid,
    pub bones: *const Bone,
    /// The name of the place.
    pub land: *const std::ffi::c_char,
    /// The lens over it, how dark the day is, and which hexes are holes.
    pub zoom: f32,
    pub off: [f32; 2],
    pub dark: f32,
    pub holes: [f32; 4],
    pub scene: bool,
    /// The studio has to take its picture again.
    pub expose: bool,
    pub full_screen: bool,
    pub quit: bool,
}
#[repr(C)]
pub struct Bed {
    pub id: u32,
    pub name: *const c_char,
    pub volume: f32,
    pub paused: bool,
    pub round: bool,
}
#[repr(C)]
pub struct Call {
    pub name: *const c_char,
    pub volume: f32,
    pub speed: f32,
}
/// A painting to keep, a piece of one to change, or one to forget.
#[repr(C)]
pub struct Picture {
    pub what: What,
    pub id: u32,
    pub name: *const c_char,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// How many ever smaller copies follow each other in `bytes`, RGBA with 8 bits each.
    pub copies: u32,
    pub bytes: *const u8,
}
#[repr(u32)]
pub enum What {
    New,
    Patch,
    Gone,
}

/// Starts the game with the paintings and sounds in `assets`. Its winters are kept where they always were.
///
/// # Safety
/// `assets` is a path that ends with a zero, or null for the source tree.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nights_open(assets: *const c_char) -> *mut Nights {
    if !assets.is_null() {
        let _ = crate::ROOT.set(unsafe { CStr::from_ptr(assets) }.to_string_lossy().into_owned().into());
    }
    let game = Game::load();
    let mut art = Art::new();
    art.solid = Set::load().filter(|_| std::env::var_os("NIGHTS_FLAT").is_none());
    Box::into_raw(Box::new(Nights { game, art, ear: Ear::new(), sheet: Sheet::default(), painting: None, patch: vec![], loops: vec![], once: vec![], names: vec![], hand: Hand::new(5) }))
}
/// # Safety
/// `n` comes from `nights_open` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nights_close(n: *mut Nights) {
    drop(unsafe { Box::from_raw(n) });
}
/// # Safety
/// `n` comes from `nights_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nights_frame(n: *mut Nights, hands: &Input, page: &mut Page) {
    let n = unsafe { &mut *n };
    n.art.letters.tidy();
    n.names.clear();
    if let Some(s) = &mut n.art.solid { s.clear() }
    let once: Vec<Once> = if let Ok(script) = std::env::var("NIGHTS_FILM") {
        n.sheet = film::roll(&mut n.art, &script, hands);
        vec![]
    } else {
        n.sheet = game::frame(&mut n.game, &mut n.art, hands);
        sound::play(&mut n.game, &mut n.ear, hands.dt)
    };
    let mut name = |s: &str| {
        n.names.push(CString::new(s).unwrap_or_default());
        n.names.last().unwrap().as_ptr()
    };
    n.loops = n.ear.playing.iter().map(|l| Bed { id: l.id, name: name(l.name), volume: l.volume, paused: l.paused, round: l.round }).collect();
    n.once = once.iter().map(|c| Call { name: name(&c.file), volume: c.volume, speed: c.speed }).collect();
    let expose = n.art.solid.as_mut().is_some_and(|s| s.expose());
    let all = n.art.solid.as_ref();
    let s = all.filter(|s| s.on);
    *page = Page {
        solids: s.map_or(std::ptr::null(), |s| s.bodies.as_ptr()),
        solid_count: s.map_or(0, |s| s.bodies.len() as u32),
        casts: all.map_or(std::ptr::null(), |s| s.studio.as_ptr()),
        cast_count: all.map_or(0, |s| s.studio.len() as u32),
        expose,
        bones: all.map_or(std::ptr::null(), |s| s.bones.as_ptr()),
        land: s.map_or(c"".as_ptr(), |s| s.place()),
        zoom: s.map_or(1., |s| s.zoom),
        off: s.map_or([0.; 2], |s| s.off.to_array()),
        dark: s.map_or(0., |s| s.dark),
        holes: s.map_or([0.; 4], |s| s.holes),
        scene: s.is_some(),
        corners: n.sheet.corners.as_ptr(),
        corner_count: n.sheet.corners.len() as u32,
        faces: n.sheet.faces.as_ptr(),
        face_count: n.sheet.faces.len() as u32,
        pieces: n.sheet.pieces.as_ptr(),
        piece_count: n.sheet.pieces.len() as u32,
        loops: n.loops.as_ptr(),
        loop_count: n.loops.len() as u32,
        calls: n.once.as_ptr(),
        call_count: n.once.len() as u32,
        full_screen: n.game.save.full,
        quit: n.game.quit,
    };
}
/// The next change among the paintings. False when there is none. `picture` is good until the next call.
///
/// # Safety
/// `n` comes from `nights_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nights_picture(n: *mut Nights, picture: &mut Picture) -> bool {
    let n = unsafe { &mut *n };
    let art = &mut n.art;
    let none = Picture { what: What::Gone, id: 0, name: std::ptr::null(), x: 0, y: 0, w: 0, h: 0, copies: 0, bytes: std::ptr::null() };
    if let Some(id) = art.gone.pop() {
        *picture = Picture { id, ..none };
        return true;
    }
    // Sheets come before the glyphs on them.
    let made = (!art.made.is_empty()).then(|| art.made.remove(0)).or_else(|| std::iter::from_fn(|| art.ready.try_recv().ok()).find(|p| art.wanted(p.id)));
    if let Some(p) = made {
        n.names.push(CString::new(art.name(p.id)).unwrap_or_default());
        let p = n.painting.insert(p);
        *picture = Picture { what: What::New, id: p.id, name: n.names.last().unwrap().as_ptr(), w: p.w, h: p.h, copies: p.copies, bytes: p.bytes.as_ptr(), ..none };
        return true;
    }
    if !art.letters.patches.is_empty() {
        let p = art.letters.patches.remove(0);
        n.patch = p.ink.iter().flat_map(|&a| [255, 255, 255, a]).collect();
        let id = art.get(&format!("gen/words{}", p.page));
        *picture = Picture { what: What::Patch, id, x: p.x, y: p.y, w: p.w, h: p.h, copies: 1, bytes: n.patch.as_ptr(), ..none };
        return true;
    }
    false
}
/// The engine has played loop `id` to its end.
///
/// # Safety
/// `n` comes from `nights_open`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nights_played(n: *mut Nights, id: u32) {
    let n = unsafe { &mut *n };
    n.ear.playing.iter_mut().filter(|l| l.id == id).for_each(|l| l.over = true);
}

/// The engine reads these as bytes: whoever moves a field here moves it in Nights.h too.
#[test]
fn both_sides_of_the_door_agree() {
    use std::mem::{offset_of, size_of};
    assert_eq!((size_of::<Input>(), offset_of!(Input, hit), offset_of!(Input, focused)), (32, 20, 28));
    assert_eq!((size_of::<Corner>(), size_of::<Piece>(), offset_of!(Piece, coat)), (36, 120, 24));
    assert_eq!((size_of::<Page>(), offset_of!(Page, loops), offset_of!(Page, bones), offset_of!(Page, quit)), (160, 48, 104, 155));
    assert_eq!((size_of::<Solid>(), offset_of!(Solid, at), offset_of!(Solid, glow), size_of::<Bone>()), (112, 32, 80, 32));
    assert_eq!((size_of::<Bed>(), size_of::<Call>(), size_of::<Picture>(), offset_of!(Picture, bytes)), (24, 16, 48, 40));
}
