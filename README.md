# Forty Nights Below 17

What you don't kill comes back.

Your village stands on the antlers of the White Hart. This winter it sinks a little every night, because the wood below pulls it down, and one beast leads the wood: the Elder. So you send three people down the stairs.

A small turn-based game about a village and a wood that remembers. A winter is eight expeditions, and every evening at home you choose the three who go. For every Elder that falls you mend a house, and for every expedition that is lost one falls in. An expedition is a room, two doors, a camp, two more doors and the den of the Elder. In a fight yours act first, in any order, and every beast shows what it will do after you. What it does hits whoever stands in the way, its own kind too, so a good place to stand is worth more than a good arrow. Beasts that are badly hurt run away, or something grows on them before your eyes. Whoever gets away has learned what hurt it, has young, and stands in your way again. From the dead you take parts, and sew them onto your own people.

## Play

```sh
UE=~/UnrealEngine ./build.sh pack   # only in a source checkout, see docs/UNREAL.md
./play.sh
```

Linux x86-64 with X11 or XWayland, Vulkan and ALSA.

| | |
| --- | --- |
| Before the first round | drag yours to where they should stand, or click one, then the hex |
| Click one of yours | they are next. Yours act in any order |
| Click a beast | walk there and use the chosen skill |
| Click the ground, then a beast | choose where to stand first |
| 1 to 4 | choose a skill. The same key again goes on to the next target. On other pages: a door, a part, what to learn at the camp |
| Tab | the next of yours who can act |
| Space, Enter | the golden button. In a fight: strike whom the keys have gone to, walk to the hex you chose, or else end the round. While the others act: hurry them along |
| Shift | hold it to look: whom every beast goes for |
| Rest the cursor on anything | what it is, and what a click would do |
| Right click, Esc | one step back. Esc with nothing to take back: the menu |
| H | the book, open at whatever the mouse lies on |
| F11 | full screen |

Seven short lessons come before the first expedition, and you can skip them. After that everything explains itself once, the first time it turns up, and the question mark (or H) opens the book at whatever the mouse lies on.

The game saves by itself, at every turn and every page, in `~/.local/share/dipkok/nights-18.json`. A file it can't read is put aside, not overwritten. Sound, music and screen settings are taken over from older versions. Their own files are never touched.

## For developers

- `docs/DESIGN.md`: the rules, and why they are what they are.
- `docs/UNREAL.md`: how the game and the engine fit together, how to build, check and pack it, and where it stands.
- `docs/CREDITS.md`: who made the music and the recordings. It goes with every package.
- `rules/`: the whole rule set without any drawing. In there, `cargo run --release --example meter -- 1200` plays expeditions with bots to check the balance.
- `src/`: `game.rs` is the hand on the game, `battle.rs` the page of a fight, `show.rs` plays the events of the rules back, `home.rs` the evening in the village, `road.rs` the way down, `night.rs` the night in the wood, `end.rs` the end, `notes.rs` the eight signs, `sound.rs` the ear, `paint.rs` the painter underneath.
