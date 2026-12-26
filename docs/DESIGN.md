# Forty Nights Below 15 · design

The code in `rules/src` is the truth, and its tests keep it. Names, texts and numbers of everything are in `rules/src/kind.rs`, one line each. This page says what they are for.

## What it is

You send three people down into a wood, room by room, with a lantern that burns down. You never kill everything, and that is the point: **whatever gets away comes back with an answer to what you did to it.** The one question of the game: whom do I let go, and what will it have learned?

Version 14 got 5 out of 10 from its player: no random mutations, still no fun, nothing of Darkest Dungeon. So 15 is about three things.

1. **Three people, not one hero.** They have a nature, something they are good at and a flaw. They are afraid, they break or rise, and they die for good.
2. **Anything can grow, on anybody.** On beasts by chance in the middle of a fight, on their young by blood, on your people by needle and thread.
3. **One turn sets up the next.** Skills and parts wait for what others do: fire, poison, sleep, a push, a kill. Whoever finds two that fit has built something.

## An expedition

| room | what is there |
| --- | --- |
| 1 | the Elder with some of its own. It only looks at you: it can't fall, and at half its HP it leaves |
| 2 and 3 | two doors each, and you see what is behind both |
| camp | one thing for everybody: sleep, talk or feed the lantern. Then the wood has its night |
| 4 and 5 | two doors each. Whoever got away stands in front, a night wiser |
| 6 | the same Elder, changed. It acts twice and nothing moves it |

- **The lantern** burns one flame a room and starts with too few. In the dark you can't see whom the beasts go for, and everybody is more afraid, but there is more to take.
- **The other door.** Whoever stood behind it was left in peace, and grows a night older for it.
- **Something strange**, or a chest, stands behind some doors. What touching it does is certain, depends on who touches it, and is written on them before.
- **You may turn round** at every door. Whoever walks out keeps what they wear.
- **After it** the wood has a whole night. Next time the three are whoever came home, with their parts, and somebody new for every grave. New people wear a part for every expedition before them, so losing somebody hurts and never ends the game. If the Elder fell, the beast you know best leads the wood, and packs are larger.

## A fight

Everybody has their own turn, in the order of speed. A turn is one click: whom to strike, and if you care, where to stand first. The page shows what the click would do before you do it: the odds, the damage, where somebody pushed will end up.

- **Beasts say what they want.** The sign over a beast shows whom it goes for and how hard. Every body wants something else: the weakest, the nearest, the most afraid, whoever stands in line, alone, or with friends. So where you stand decides who is bitten.
- **Friends beside the target** make critical hits more likely.
- **The ground** does half of the work: rock and bodies hurt whoever is pushed into them, thorns too, water costs a turn, ice slides on, a pit takes whoever falls.
- **Half its HP**: a beast runs, two times in three, or it changes, once in three. Whoever runs is gone in a round or two if nobody stops it. Old ones never run.
- **The Edge.** Somebody at 0 HP still stands and still fights. From there on every hit is a coin, and one in four is the end.
- **Fear** comes from critical hits, from the dark, from friends who fall. At 10 they break, and their nature takes the turn, or they rise.
- **Long fights end by themselves**: from round 12 on whatever can run runs.

## What grows

| | on whom | from where |
| --- | --- | --- |
| 6 gifts | beasts | every body is born with one. A second is learned from what hurt it: arrows make it swift, blows give it a shell, pushes wings, fire embers, poison venom |
| 8 wild things | beasts | by chance: at half its HP in a fight, at birth, or from a parent. Two heads, two hearts, glass, a giant |
| 36 parts | people | six bodies, six places. What lies on the ground after a fight. Sewn on for good |
| 24 skills | people | eight for each class. Everybody has the first of theirs and three by chance |
| 7 natures, 16 quirks | people | born with them. A nature also decides what they do when they break |

**The night** (`wood.rs`): whoever lives and has met you is a night older. Whoever got away learns the answer to what hurt it most. Mothers are those who got away first, then the oldest, and they look for a father who has the answer the wood needs. Young ones have their gift and perhaps their wild thing from a parent, and the page of the night shows from which. No body is ever more than a third of the wood.

**Parts that go together** (`Tie`): every part makes something, waits for something, or both. `goes` finds the pairs, and the page where you sew shows them, before you do.

## Is it fun, and is the idea true?

`meter` plays with bots (`rules/src/bot.rs`): `careful` looks at everything, `ahead` also thinks of the next turn, `clumsy` errs like a person, `first` takes the first thing there is, `far` keeps away, `random` sews at random, `none` sews nothing.

600 runs, 26 December 2026. The numbers move with the rules, so measure again before you trust them.

| question | measured |
| --- | --- |
| the Elder falls: careful, clumsy, first | 69, 49, 32% |
| the same careful hand, but parts at random, or none at all | 53, 29% |
| changes in the middle of a fight, an expedition | 2 to 3 |
| beasts that get away, an expedition | 2 |
| people on the Edge, and dead | 4.2, and 1.3 |

So parts are worth 40 points, and choosing them well 15. What no bot can say is whether he starts a second one by himself. That is the only test that counts.

## Tried and dropped

- **One hunter, forty nights, twenty hunts** (14): right numbers, no people. Nobody to be afraid for.
- **Children that can't be hurt by what killed their mother** (14): true to the idea, and a lock that needs a key. Now an answer halves, and it belongs to whoever got away.
- **Everything visible, nothing by chance** (14): a puzzle with one best answer three turns in four. Now there are odds, and you see them first.
- **A village to come home to**: left out of this slice. One expedition has to be good first.
- **Items, levels, money**: what grows on somebody is all three.

## How to measure

In `rules/`, `cargo run --release --example`:

- `meter -- 1200 1 bots trips lineups folk parts worth` how expeditions end, and what every part is worth.
- `watch -- 7` one expedition as text, turn by turn.
- `saves -- <folder> <seed> <expeditions>` a save of every page, for pictures.

`cargo test --release` in `rules/` checks every skill, trick, part, quirk, nature, wild thing and ground. In the game, `cargo test --release` plays whole expeditions through the real pages by clicking only what is on them (`src/tests.rs`).

Change one thing at a time.
