//! Forty Nights Below without a window: the rules, the pages and the figures, ready for an engine to show and to sound.
//! `bridge` is the door to it. Unreal's side of the door is engine/Source/FortyNights.
mod battle;
mod book;
pub mod bridge;
mod card;
mod dress;
mod end;
mod field;
mod film;
mod game;
mod hand;
mod home;
mod icon;
pub mod kit;
mod lesson;
mod letters;
mod limb;
mod night;
mod notes;
mod pages;
pub mod paint;
mod road;
mod show;
mod solid;
mod sound;
mod story;
mod talk;
#[cfg(test)]
mod tests;

static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Where the paintings and sounds are: where the engine says, in the source tree otherwise.
pub fn assets() -> std::path::PathBuf {
    ROOT.get().cloned().unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"))
}
