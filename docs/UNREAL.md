# The Unreal version

Branch `unreal`. `main` stays the Bevy version (13.0, unfinished: docs/13/durum.md) until this one is better in every way.

## How it is built

- **The game** is `rules/` and `src/`, in Rust, without any engine. Every frame it answers with a list: painted pieces in the order they lie on each other, already bent by their bones, words as glyphs, the light of the valley, and what sounds. `src/bridge.rs` is the door, in plain C.
- **Unreal** is `engine/`. `NightsStage` hands the game mouse and keys, uploads its paintings and plays its sounds. `NightsSheet` draws the list as one primitive, through six materials (`engine/Shaders/Figure.ush`).
- `engine/Content` is made by `engine/Tools/make.py` from the shader and `assets/audio`, never by hand, and is not in git. Paintings are read from `assets/` while the game runs.
- `src/` keeps its place and names, so that the unfinished branches of 13 (fights, beasts, village, motion) still merge.

## Building it

The engine (5.8.4) is on the PC with the RTX 3070 (`ssh ev3070`, `~/UnrealEngine`), and a copy of this tree is in `~/fnb`. There: `UE=$HOME/UnrealEngine ./build.sh pack`, 40 seconds when little has changed. Bring `dist/Linux` here with rsync; `./play.sh` starts it. The package needs no engine.

## Checks without an engine

- `cargo test --release` (the game), `cargo test --release -p nights-rules` (the rules)
- `cargo run --release --example snap -- <folder> wait=1 snap=title Return wait=2 snap=story` paints any page exactly. It is the reference for Unreal's picture.
- `... --example snap -- <folder> Return monkey=1,240` plays with random hands and tells how long a frame takes.

## Checks with the engine

- `snap` leaves a tape of everything the hands did. The game started with `-NightsTape=<folder>/tape` plays it again, puts its own pictures in `<folder>/ue/` and its frame times in `ue/times.txt`, and quits. Give both `NIGHTS_SEED=7` and the same save, or it is another winter. Works in the finished game too.
- `NIGHTS_PLAIN=1` turns off everything the Bevy version did not have. Then the two pictures must be equal.
- `-RenderOffScreen` opens no window. For sound without speakers: `SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=<file>` (6 channels, f32, 48 kHz). `PULSE_SINK` does **not** work: the engine picks the speakers itself.
- For mouse, keys and full screen: `Xvfb` with `metacity` and `MESA_VK_WSI_DEBUG=sw`. `gamescope --backend headless` stretches the window, so clicks land elsewhere, and it never lets a window leave full screen.

## Traps

- **`r.PSOPrecaching=0` must stay.** Without it Mesa's driver (26.3, Vega) dies at start in `CreateComputePipeline`, compiling shaders the game never uses.
- The finished game ignores `-dpcvars`. Settings for a trial go in `~/.config/Epic/FortyNights/Saved/Config/Linux/Engine.ini`. Delete it afterwards.
- Textures wait for the garbage collector, once a minute. Hence `ReleaseResource` when the game lets a painting go.
- Two copies replaying a tape at full speed side by side filled 31 GB and the kernel killed one. Replay one at a time.

## Where it stands (25 December 2026)

Done: the game runs without Bevy, all pages, checked by eye against the Bevy pictures; 18 tests; 24 minutes of random hands without a crash, 99 of 100 frames under 1 ms of thought.

Written but never compiled: everything in `engine/`. It waits for the engine, which needs an Epic login (unrealengine.com/linux). It goes on the PC with the RTX 3070 (`ssh ev3070`, 139 GB free); this laptop has 12 GB.

Next: compile, compare with `snap` page by page, sounds by ear, frame times (also on the laptop's Vega). Then what Unreal is for: light that knows the shape of a figure, depth when the camera moves, glow, weather. Then `build.sh pack` and `play.sh`.

Known difference: where a bent body folds over itself, its shadow is drawn twice as dark. Bevy used the depth buffer against that.
