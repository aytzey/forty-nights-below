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
- `cargo run --release --example snap -- <folder> wait=1 snap=title Return wait=2 snap=story` paints any page exactly. It is the reference for Unreal's picture. The save it plays is `$XDG_DATA_HOME/dipkok/nights-18.json`, so set that to a folder of its own.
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

## The scene (version 17)

A fight is no longer painted: it is a small lit scene of real models, and the page of before (hexes, bars, arrows, words) lies in it and over it. A place without a stage file in `assets/stage` is still painted. So is a fight with anybody who has no model, and every fight with `NIGHTS_FLAT` in the environment. `examples/snap.rs` and the tests always paint.

- **Rust says what is where.** `src/solid.rs` works out every bone of every body and hands them over as `Solid` and `Bone` (`src/bridge.rs`). One unit of the board is one centimetre; `world` turns a place on the page into a place in the scene, and a test proves that the camera shows both on the same spot. `assets/stage/<painting>.txt`, one for each of the twelve places, says how the sun, sky and haze are, and what stands round the board, a line each: change it (in `dist/Linux/FortyNights/assets/stage` for the packed game) and start the game again. In a scene one looks down from higher up than on a painted page: `scene` in `src/field.rs`, and the same camera in `NightsScene.cpp`.
- **Unreal lights and draws it.** `NightsScene.cpp`: one sun with a shadow, the sky, haze, shading in the corners, and `Pace`, which draws the scene smaller when the graphics card needs more than 14.6 ms and larger when it has time. What is written on the page stays at full size. `engine/Shaders/Solid.ush` holds the paint of bodies, stone, water, holes, sun shafts and the last grade.
- **A piece of the page can lie in the scene**: its corners carry `far`, how much smaller things are at that place. Every paint material exists three times: alone, over a scene, in a scene.
- **Making a model** (all on ev3070, `~/ucboyut`): a picture on plain grey (`art/raw/v18`), Pixal3D turns it into a model, `hiza` stands it upright and to size, and `tools/solid/` does the rest. `cast.py` holds a skeleton and the moves of each body, in centimetres and degrees; `rig.py` hangs the model on it and writes the `.fbx` (`sheet` draws every move first: look at it); `moves.py` writes `assets/solid/<name>.moves`, which is all the game reads; `thing.py` is for what never bends; `ground.py` makes the paving stones, the old paving beyond the board, soil, pools, the wood behind and the shafts of sun from the pictures `t-*`. `make.py` then imports whatever is new.
- **What grows on a body** is a model of its own on one of its bones. `tools/solid/worn.py` says how each lies in the hand of its picture, and where it hangs on whom; it writes `assets/solid/worn.txt`. A part without a model simply isn't there. The second head is the body's own, cut off by `thing.py`: always from the full mesh and after welding, or only splinters are left.
- **Nobody looks like somebody else.** Each class has three looks: a painted face (`assets/solid/face-<class><look>.png`) and a cloth of its own colour. The model is the same; `NightsDress` in `Solid.ush` turns the hue of the cloth. `tools/solid/dress.py` shows what comes out before anything is built: change both. `suits` in the rules gives newcomers a name that goes with the face.
- **The studio**: on a page without a board whoever stands there is filmed in a room of its own (`assets/stage/studio.txt`), and the page shows the picture. `shoot` in `src/solid.rs` lays the shots out on one film of 2048 by 2048 and measures each body with all it wears, so nobody is cut and small faces stay sharp. When the film is full everything on it gets smaller: count the points, not the pictures.
- **Pages** have their ground painted in the look of the scenes, flat and bare where somebody stands. The village is two paintings of the same place, `home` in ruins and `home-whole`: `plot` in `src/home.rs` says which piece of the second lies over the first for each house. Paint them anew only as a pair, or the pieces won't meet.
- A list in Unreal's Python hands out copies. `slots[i].x = 1` changes nothing; put the slot back.
- A plain hexagon has its flat sides where `cos(t % 60° - 30°)` is 1. For a day the stones were turned by 30 degrees and looked like round slabs with holes between them.
- An uncooked game paints new materials black for its first seconds. Judge pictures of the packed game only.
- Kill the game itself, not `FortyNights.sh`: the script dies and the game goes on in the dark.

## Where it stands (27 December 2026, version 17)

Version 17 is the fight of 16 on fields of 12 by 7 hexes, as scenes of real models, with the village and the winter of eight expeditions (`docs/DESIGN.md`, "A winter"). Saves are `nights-18.json`; those of older versions stay as they are.

- `assets/maps/<place>.png` are pictures of the empty scenes, for the doors and the page after a fight. Whenever a stage file changes, take that one anew: start the packed game with `NIGHTS_BARE=1` on a save that is in a fight there.
- A model that is missing is only a line in the log ("no model"), and the scene goes on without it. A new stage file therefore works before all its models exist.
- Things need only the first pass over the shape: 35 seconds instead of two to five minutes, and nothing runs out of memory on the card. Bodies and heads get the second pass as well (`fine` in `~/ucboyut/betik/uret.py`).
- The model server on ev3070 needs `--disable-pinned-memory --fast-disk`, or it takes 12 GB of memory instead of 7 and the kernel kills it, or somebody else.
- The painter of `examples/snap.rs` draws no scene, no water and no ice: look at those in the engine.

Never done: sound judged by ear, other computers than these two, Windows, the lessons timed with somebody who doesn't know the game.
