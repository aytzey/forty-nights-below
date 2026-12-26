# Forty Nights Below 14

The wood learns your hand.

Your village stands on the antlers of the White Hart. This winter its bell fell silent, Mina went down to look, and the Hart sinks deeper every night. You have forty nights, and twenty hunts.

A small turn-based game about being hunted by whatever you teach. What you did last to a beast can't hurt its child. Whoever you leave alive grows up, has children, and hands on what it has learned. The oldest of them waits for you on every fifth hunt, and at the end the White Hart, which can't be hurt by the two ways you used most.

Three hunters: Lal shoots, Boran throws, Saye burns. Gear, prices, valleys and packs are different every winter.

## Play

```sh
UE=~/UnrealEngine ./build.sh pack   # only in a source checkout, see docs/UNREAL.md
./play.sh
```

Linux x86-64 with X11 or XWayland, Vulkan and ALSA.

| | |
| --- | --- |
| Click a teal hex | walk there, one flame a step |
| Click a beast | your first skill |
| 1 to 5 | pick a skill, or send the beast that walks with you, then click a golden hex |
| Rest on End turn, or hold Tab | see the next turn |
| Z, X, C | use what is in your pockets, no flame |
| H | go home, once you have what you came for |
| Space | end the turn |
| Hold Space or the mouse button | hurry the pack and the night along |
| Esc, right click | put a skill away, open the menu |
| F11 | full screen |

Red hexes are hit when you end your turn, whoever stands there. Step aside, and they hit each other. Nothing in a fight is random: rest the cursor on anything you can do and the game shows what comes of it.

You may fall twice. The third time ends the winter.

Your winter is saved after every action in `~/.local/share/dipkok/nights-14.json`. Settings and wins are taken over from versions 9 to 13, a winter in progress is not. Older saves are left alone.

## For developers

- `docs/DESIGN.md`: the rules, their numbers and why they are what they are. A test keeps its tables true.
- `docs/UNREAL.md`: how the game and the engine fit together, how to build, check and pack it, and where it stands.
- `rules/`: the whole rule set without any drawing. `cargo run --release -p nights-rules --example meter -- 48 human` plays it with bots to check the balance.
- `src/`: `battle.rs` draws the board, `show.rs` plays the events of the rules back, `night.rs` tells the night in the wood, `village.rs` and `town.rs` are home, `pages.rs` the other pages, `notes.rs` is Mina's notebook, `paint.rs` the painter underneath.
