# Forty Nights Below 15

What you don't kill comes back.

Your village stands on the antlers of the White Hart. This winter it sinks a little every night, because the wood below pulls it down, and one beast leads the wood: the Elder. So you send three people down the stairs.

A small turn-based game about three people, one lantern and a wood that remembers. An expedition takes about half an hour: six rooms and a camp. Beasts that are badly hurt run away, or something grows on them before your eyes. Whoever gets away has learned what hurt it, has young, and stands in your way again after the camp. From the dead you take parts, and sew them onto your own people. Whoever comes home keeps what has grown on them. Whoever doesn't is a name on the page.

## Play

```sh
UE=~/UnrealEngine ./build.sh pack   # only in a source checkout, see docs/UNREAL.md
./play.sh
```

Linux x86-64 with X11 or XWayland, Vulkan and ALSA.

| | |
| --- | --- |
| Click a beast | walk there and use the chosen skill |
| Click the ground, then a beast | choose where to stand first |
| 1 to 4 | choose a skill. On other pages: a door, a part, what to do at the camp |
| E | wait: act later in this round |
| Space, Enter | the golden button. While the others act: hurry them along |
| Tab or Shift | hold it to look: whom every beast goes for |
| Rest the cursor on anything | what it is, and what a click would do |
| Right click, Esc | one step back. Esc with nothing to take back: the menu |
| F11 | full screen |

That is all there is to learn. Eight short signs say it when it happens for the first time, and "How to play" in the menu shows them again.

The game saves by itself, at every turn and every page, in `~/.local/share/dipkok/nights-15.json`. A file it can't read is put aside, not overwritten. Sound, music and screen settings are taken over from versions 9 to 14. Their own files are never touched.

## For developers

- `docs/DESIGN.md`: the rules, and why they are what they are.
- `docs/UNREAL.md`: how the game and the engine fit together, how to build, check and pack it, and where it stands.
- `docs/CREDITS.md`: who made the music and the recordings. It goes with every package.
- `rules/`: the whole rule set without any drawing. In there, `cargo run --release --example meter -- 1200` plays expeditions with bots to check the balance.
- `src/`: `game.rs` is the hand on the game, `battle.rs` the page of a fight, `show.rs` plays the events of the rules back, `road.rs` the way down, `night.rs` the night in the wood, `end.rs` the end, `notes.rs` the eight signs, `sound.rs` the ear, `paint.rs` the painter underneath.
