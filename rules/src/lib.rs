//! The whole rule set of Forty Nights Below, without any drawing. See docs/DESIGN.md.
mod board;
pub mod bot;
mod fight;
mod kind;
mod mind;
mod trip;
mod wood;
pub use board::*;
pub use fight::*;
pub use kind::*;
pub use trip::*;
pub use wood::*;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Dice(pub u64);
impl Dice {
    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn pick(&mut self, n: usize) -> usize {
        (self.draw() % n as u64) as usize
    }
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.pick(i + 1));
        }
    }
}
/// TRIAL ONLY, goes out again: numbers that can be changed from outside while the rules are measured.
pub mod knob {
    use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
    pub static K: [AtomicI32; 40] = [const { AtomicI32::new(i32::MIN) }; 40];
    pub fn of(i: usize, plain: i32) -> i32 {
        match K[i].load(Relaxed) { i32::MIN => plain, n => n }
    }
}
