# Forty Nights Below 12

What you spare comes back stronger, and it has children.

Your village stands on the antlers of the White Hart. This winter its bell fell silent, Mina went down to look, and the Hart sinks deeper every night. You have forty nights.

A small turn-based game about a village, the ways below it and the beasts you raise. Choose a way down, a prize at its end and how far you dare to go: what is in your sack is only yours once you are home. Every hunter you leave alive may be a parent tonight, and you choose both. Pair a fox with a shellback and an armored fox is born. It can fight beside you, or live in the Den and run errands while you are away.

Gear, prices, maps and packs are different every winter, and what you do in one valley waits for you in a later one. An Elder comes on nights 10, 20 and 30, the White Hart on night 40. Falling costs nights and your sack, not the winter.

## Play

```sh
UE=~/UnrealEngine ./build.sh pack   # only in a source checkout, see docs/UNREAL.md
./play.sh
```

Linux x86-64 with X11 or XWayland, Vulkan and ALSA. Keep `dipkok` beside `assets/`.

| | |
| --- | --- |
| Click a teal hex | walk there, 1 action point (AP) a step |
| Click a hunter | strike it with your first skill |
| 1 to 5 | pick a skill, then click a golden hex |
| The number on your beast, or a click on it | send your beast: 1 AP, once a turn |
| Rest on End turn, or hold Tab | see where they will stand next turn |
| Z, X, C | use what is in your pockets, no AP |
| B | your things |
| H | go home, on the map |
| Space | end the turn |
| Hold the mouse button | hurry the pack along |
| Esc, right click | put a skill away, open the menu |
| F11 | full screen |

Red hexes are where the pack will strike when you end your turn, whoever stands there. A blow belongs to its hunter: push the hunter and its red hexes move along, onto its own friends if you like.

Nothing in a fight is random. Hover over anything you can do and the game shows the AP it costs, the harm it does and every blow you would take tonight.

A golden ring means a hunter is off balance: driven into something, stunned, or hit by another beast. Your next hit on it counts double.

At 0 HP a hunter kneels. **Finish** it for XP and its line ends. **Spare** it and you learn its skill, but it will be back.

Your winter is saved after every action in `~/.local/share/dipkok/nights-13.json`, and so is the Grove. The Grove, settings and dawns seen are taken over from version 11, 10 or 9, a descent in progress is not. Older saves are left alone.

## For developers

- `docs/DESIGN.md`: the rules, their numbers and why they are what they are.
- `rules/`: the whole rule set without any drawing. `cargo test -p nights-rules`, and `cargo run --release -p nights-rules --example meter -- 48 T` plays it with bots to check the balance.
- `src/show.rs` plays the events of the rules back as animation, `src/battle.rs` draws the board, `src/village.rs` the story, the village and the trips, `src/town.rs` everybody who walks about in it, `src/pages.rs` the other pages, `src/paint.rs` is the painter underneath.
- `art/prompts` and `art/raw`: the brief and the uncut painting behind every picture. `tools/cut.py` turns a pose sheet into a game strip, `tools/thumbs.py` makes the small Grove portraits.
