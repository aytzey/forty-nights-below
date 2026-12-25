//! The whole rule set of Forty Nights Below, without any drawing. See docs/DESIGN.md.
mod board;
mod camp;
mod elder;
mod fight;
mod folk;
mod hero;
mod item;
mod pack;
mod run;
mod scene;
pub use board::*;
pub use camp::*;
pub use fight::*;
pub use folk::*;
pub use hero::*;
pub use item::*;
pub use pack::*;
pub use run::*;
pub use scene::*;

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
/// LAB: numbers from outside, only while tuning.
pub fn lab(name: &str, or: i32) -> i32 {
    static ALL: std::sync::OnceLock<Vec<(String, i32)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| std::env::var("LAB").unwrap_or_default().split(',').filter_map(|p| { let (a, b) = p.split_once('=')?; Some((a.to_string(), b.parse().ok()?)) }).collect()).iter().find(|k| k.0 == name).map_or(or, |k| k.1)
}
