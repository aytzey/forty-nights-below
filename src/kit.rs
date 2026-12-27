//! What the pages need besides the rules: vectors, the hands of the player, and a short word for Default.
pub use bevy_math::{FloatExt, Quat, Rect, Vec2, Vec3, Vec4, Vec4Swizzles, vec2, vec3, vec4};

pub fn default<T: Default>() -> T {
    T::default()
}

/// Keys the game listens to. The number of each is its bit in `Input::hit`; the engine has the same list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum KeyCode {
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Enter,
    NumpadEnter,
    Space,
    Escape,
    KeyB,
    KeyC,
    KeyE,
    KeyH,
    KeyX,
    KeyZ,
    F11,
    Tab,
}

/// One frame of the outside world.
#[derive(Clone, Copy, Default, Debug)]
#[repr(C)]
pub struct Input {
    /// Seconds since the last frame.
    pub dt: f32,
    /// The window and the cursor in it, in pixels from the upper left. A cursor outside is far below zero.
    pub size: [f32; 2],
    pub mouse: [f32; 2],
    /// Keys that went down in this frame.
    pub hit: u32,
    /// Shift is held.
    pub look: bool,
    /// The left button or Space is held: things go faster.
    pub left: bool,
    pub left_hit: bool,
    pub right_hit: bool,
    pub focused: bool,
}
impl Input {
    pub fn just_pressed(&self, k: KeyCode) -> bool {
        self.hit >> k as u32 & 1 == 1
    }
}
