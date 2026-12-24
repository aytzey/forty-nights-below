//! The whole rule set of Forty Nights Below, without any drawing. See docs/DESIGN.md.
mod board;
mod elder;
mod fight;
mod folk;
mod hero;
mod hers;
mod home;
mod item;
mod life;
mod pack;
mod run;
mod say;
mod scene;
mod tale;
mod trip;
pub use board::*;
pub use fight::*;
pub use folk::*;
pub use hero::*;
pub use hers::*;
pub use home::*;
pub use item::*;
pub use life::*;
pub use pack::*;
pub use run::*;
pub use say::*;
pub use scene::*;
pub use tale::*;
pub use trip::*;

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

