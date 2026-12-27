# The Unreal version

Branch `unreal`, version 15. `main` stays the Bevy version (13.0, unfinished: docs/13/durum.md).

## How it is built

- **The game** is `rules/` and `src/`, in Rust, without any engine. Every frame it answers with a list: painted pieces in the order they lie on each other, already bent by their bones, words as glyphs, the light of the valley, and what sounds. `src/bridge.rs` is the door, in plain C.
- **Unreal** is `engine/`. `NightsStage` hands the game mouse and keys, uploads its paintings and plays its sounds. `NightsSheet` draws the list as one primitive, through seven materials (`engine/Shaders/Figure.ush`).
- `engine/Content` is made by `engine/Tools/make.py` from the shader and `assets/audio`, never by hand, and is not in git. Paintings are read from `assets/` while the game runs.
- `tools/sounds.py` cuts the newer sounds from the recordings named in `docs/CREDITS.md`. The recordings themselves are not in git.

## Building it

The engine (5.8.4) is on the PC with the RTX 3070 (`ssh ev3070`, `~/UnrealEngine`), and a copy of this tree is in `~/fnb`. There: `UE=$HOME/UnrealEngine ./build.sh pack`, 40 seconds when little has changed. Bring `dist/Linux` here with rsync; `./play.sh` starts it. The package needs no engine.

## Checks without an engine

- `cargo test --release` (the game), `cargo test --release -p nights-rules` (the rules)
- `cargo run --release --example snap -- <folder> wait=1 snap=title Return wait=2 snap=story` paints any page exactly. It is the reference for Unreal's picture. The save it plays is `$XDG_DATA_HOME/dipkok/nights-16.json`, so set that to a folder of its own.
- `... bot=9` lets a careful player decide nine things, `... live=1` names every painting that came too late.
- `... --example snap -- <folder> Return monkey=1,240` plays with random hands and tells how long a frame takes.

## Checks with the engine

- `snap` leaves a tape of everything the hands did. The game started with `-NightsTape=<folder>/tape` plays it again, puts its own pictures in `<folder>/ue/` and its frame times in `ue/times.txt`, and quits. Give both `NIGHTS_SEED=7` and the same save, or it is another wood. Works in the finished game too.
- `NIGHTS_PLAIN=1` turns off everything the Bevy version did not have. Then the two pictures must be equal.
- `-RenderOffScreen` opens no window. For sound without speakers: `SDL_AUDIO_DRIVER=disk SDL_AUDIO_DISK_OUTPUT_FILE=<file>` (6 channels, f32, 48 kHz). `PULSE_SINK` does **not** work: the engine picks the speakers itself.
- For mouse, keys and full screen: `Xvfb` with `metacity` and `MESA_VK_WSI_DEBUG=sw`. `gamescope --backend headless` stretches the window, so clicks land elsewhere, and it never lets a window leave full screen.

## Traps

- **`r.PSOPrecaching=0` must stay.** Without it Mesa's driver (26.3, Vega) dies at start in `CreateComputePipeline`, compiling shaders the game never uses.
- The finished game ignores `-dpcvars`. Settings for a trial go in `~/.config/Epic/FortyNights/Saved/Config/Linux/Engine.ini`. Delete it afterwards.
- Textures wait for the garbage collector, once a minute. Hence `ReleaseResource` when the game lets a painting go.
- Two copies replaying a tape at full speed side by side filled 31 GB and the kernel killed one. Replay one at a time.

## Pictures

Since version 17 everything looks like a still from a film: real fur, cloth, stone and light. No outlines, no brush strokes, frames as thin lines in the page's own dark.

- Figures are photographed pose by pose over the older ones, so bones, sizes and timing stay. `tools/skin.py` cuts the two sheets of a figure into its strip, `tools/rig.py fit` carries the joints over and `look` draws them, `build` makes `assets/rig/figures.bin` out of `tools/joints.json`. Look at every pose: a wrong joint tears an arm off, and a sheet can come with five legs.
- A variety is photographed over the sheets of its own body: the same two sizes (`skin.py` prints them), and `rig.py same A=B` for its joints.
- `tools/pieces.py` cuts all other sheets: stones, water, parts, pictures of skills, effects, pages.
- `src/paint.rs` draws frames, cards, buttons and bars itself. There are no pictures for them.

## Light and depth

- `tools/relief.py` reads the shape out of every painting once (MoGe v1, MIT; v2 and v3 may not be sold) and writes `assets/relief/<name>.png`: slope in red and green, nearness in blue. New or changed paintings need it again, on ev3070.
- `Canvas::light` lays the hour and the lamps over the painting below it; the relief gives stones, fur and wood their lit and their dark side. Each land has its own beam colour, the moon takes over at night (`lamps` in `src/field.rs`).
- `place` in `src/field.rs` lists the places: painting, whose stones and water stand on it, light, colour of the lines, and where the ground begins. `rim` dresses that edge with the small `kit/<land>-up` and `-lie` pictures.
- A bent shadow folds over itself, and three layers of it are black. `Canvas::lay` keeps one. It looks like a bad number in the shader and is not.
- `Layer::Deep`: near paint slides over far paint when the cursor moves. The ground of a valley stays still, or the hexes would leave it.
- `Canvas::mirror` lays whoever stands on a shore upside down into water and ice, between the bottom of the pool and its rim, cut to the hexes.
- `Canvas::backdrop` holds the list of painted flames; every one of them burns.
- `NIGHTS_PLAIN=1` turns off everything the software painter in `examples/snap.rs` cannot do. Then both must paint the same page; set `r.Tonemapper.Sharpen=0` in `Engine.ini` before every run, the game deletes that file.

## Where it stands (27 December 2026, version 16.1)

Version 16 is the fight in which every beast shows what it will do and can be made to do it to its own kind. 16.1 has the same rules, new pictures throughout (see Pictures) and explains itself: seven lessons, a book, and a slip the first time something turns up. The village and the winter of eight expeditions are not in it yet: their rules are on the branch `v16-winter`, and `folk/*` but Edda, `village/*` and `hart*` are still the old drawings.

Measured with the packed game on the laptop's Vega at 1920x1080: the graphics card draws half of a fight's frames in 9 ms and 99 of 100 in 12.5, the worst in 13.5. Whole frames over 20 ms come almost only while a page is read in; a tape lists them in `ue/times.txt`.

The painter of `examples/snap.rs` draws no water and no ice: look at those in the engine.

Never done: sound judged by ear, other computers than these two, Windows, the lessons timed with somebody who doesn't know the game.
