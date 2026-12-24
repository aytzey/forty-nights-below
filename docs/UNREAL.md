# The Unreal version

Branch `unreal`. `main` stays the Bevy version (13.0, unfinished: docs/13/durum.md) until this one is better in every way.

## How it is built

- **The game** is `rules/` and `src/`, in Rust, without any engine. Every frame it answers with a list: painted pieces in the order they lie on each other, already bent by their bones, words as glyphs, the light of the valley, and what sounds. `src/bridge.rs` is the door, in plain C.
- **Unreal** is `engine/`. `NightsStage` hands the game mouse and keys, uploads its paintings and plays its sounds. `NightsSheet` draws the list as one primitive, through four materials (`engine/Shaders/Figure.ush`).
- `engine/Content` is made by `engine/Tools/make.py` from the shader and `assets/audio`, never by hand, and is not in git. Paintings are read from `assets/` while the game runs.
- `src/` keeps its place and names, so that the unfinished branches of 13 (fights, beasts, village, motion) still merge.

## Checks without an engine

- `cargo test --release` (the game), `cargo test --release -p nights-rules` (the rules)
- `cargo run --release --example snap -- <folder> wait=1 snap=title Return wait=2 snap=story` paints any page exactly. It is the reference for Unreal's picture.
- `... --example snap -- <folder> Return monkey=1,240` plays with random hands and tells how long a frame takes.

## Where it stands (25 December 2026)

Done: the game runs without Bevy, all pages, checked by eye against the Bevy pictures; 18 tests; 24 minutes of random hands without a crash, 99 of 100 frames under 1 ms of thought.

Written but never compiled: everything in `engine/`. It waits for the engine, which needs an Epic login (unrealengine.com/linux). It goes on the PC with the RTX 3070 (`ssh ev3070`, 139 GB free); this laptop has 12 GB.

Next: compile, compare with `snap` page by page, sounds by ear, frame times (also on the laptop's Vega). Then what Unreal is for: light that knows the shape of a figure, depth when the camera moves, glow, weather. Then `build.sh pack` and `play.sh`.

Known difference: where a bent body folds over itself, its shadow is drawn twice as dark. Bevy used the depth buffer against that.
