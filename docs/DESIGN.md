# Forty Nights Below 17 · design

The code in `rules/src` is the truth, and its tests keep it. Names, texts and numbers of everything are in `rules/src/kind.rs`, one line each. This page says what they are for.

## What it is

You send three people down into a wood, room by room. You never kill everything, and that is the point: **whatever gets away comes back with an answer to what you did to it.** The question of the game: which trick do I play tonight, and what will the wood have learnt from it tomorrow?

Version 15 got 6 out of 10 in nine minutes: "it is like a demo", "I can't cheese, I can't make a strategy in fights", nothing to come home to. So 16 is about two things.

1. **A fight one can plan.** Yours act first and in any order, every beast tells the truth about what it will do, and a beast's trick hits its own kind three times as hard. Twelve tricks come out of that, and the book says how each is done.
2. **A home** (since 17): the village, wounds that last, graves with a line on them, a winter of forty nights.

What stays from 15: three people with a nature and a flaw who are afraid and can die, parts that grow on beasts and are sewn on people, a wood that has young.

## A winter

Eight expeditions of five nights. The village sinks, and after the eighth it is spring: the last page says how the winter went.

- **Four live at home, six with the Den.** Three go down, and you choose them every evening. Whoever goes keeps their wound, whoever stays at home for one expedition loses it. That is the question of the evening: the best three, or the well ones.
- **A house for every Elder.** All four are ruins at first. When the Elder falls you may mend one, whichever you want. When an expedition is lost the house mended last falls in again.
- Den: six people instead of four. Market: three parts on a table every evening, one is yours. Forge: one hex of thorns before every fight, where you want it. Tower: from home you see the first room and both doors behind it.
- **Somebody new** comes after an expedition while there is a bed, of the class you have fewest of, with up to three parts already.
- **The dead** lie beside the houses, with a line about how they fell.

No money, no menus, nothing to upgrade twice. A house does one thing.

## An expedition

| room | what is there |
| --- | --- |
| 1 | four beasts. On the first expedition always a grown Boar, a grown Shellback, a young Fox and a young Newt, on ground with thorns only, and one of yours can always be moved so that the Boar runs into a friend |
| 2 | two doors: four beasts, or something strange or a chest |
| camp | all heal 11 and lose 3 fear. **One of the three learns one of two skills.** Then the wood has its night |
| 3 | two doors, five beasts each. Whoever got away stands in front, a night wiser |
| the den | the Elder and three more. Whoever got away tonight is among them. The board stays the same as long as this Elder lives |

- **Down is not dead.** After a fight that was won everybody gets up, with a quarter of their HP and a wound (4 HP less until they have stayed at home for one expedition). In a lost one whoever fell last stays behind, and the other two come home.
- **A mark, one for life,** comes from what happened to somebody (the first six `Quirk`s). The seven others are flaws they are born with.
- **After a fight** you take one part, one more if nothing got away.
- **Something strange** does what is written on whoever would touch it, and nothing else.
- **You may turn round** at every door.
- **After it** the wood has a whole night. If the Elder fell, the beast you know best leads the wood, in a den of its own. Beasts have more HP every time: `EXTRA` in `trip.rs`, the one screw for how hard the game is.

## A fight

A round is yours, then theirs.

1. **Placing.** Before the first round you put your three on any free hex of the first four columns. Signs and threads are there already.
2. **Yours, in any order.** Click one of yours, then a beast, or the ground first to choose where to stand. One order each: a walk, a skill, or both. Before you click the page shows what comes of it: damage, who falls, where somebody pushed ends up, and every sign that changes.
3. **Theirs, one after the other,** in the order of the numbers over their heads. The Elder acts twice.

### Signs

`Fight::signs()` plays the whole round of the beasts on a copy, each roll in the middle. So a sign knows what the beasts before it will have done. It says what it does, the most it can do, whom it hits **first** (that is where the thread ends) and whom it throws into a pit. 94 of 100 come true, 93 of 100 among those that hit their own kind; the rest is luck with the dice. A test watches this. A sign must never lie on purpose: nothing about a beast's wish is hidden.

Each body wants somebody else: the Fox the weakest, the Shellback the nearest, the Moth the most afraid, the Boar whoever stands in a straight line, the Toad whoever stands alone, the Newt whoever stands with friends.

Only grown beasts have their trick: Pounce, Quake, Dust, Charge, Tongue, Blaze. **It hits the first body in its way, its own kind critically.** That one rule is most of the game.

### Damage

- A plain order does 3 to 6. A **critical** one three times as much to a beast (twice to a person): one hit in ten by chance, every hit of Watch, and **every hit on a beast that is held**.
- **Held** is asleep, pinned or in the water. Whoever is held can't fly either.
- **A push goes on through the body it meets,** by one hex. Whatever stops a beast hurts it: 12.
- An answer of the wood halves damage of its kind, critical or not. It never forbids it.
- **Half its HP**: a beast runs, two times in three, or it changes. Whoever runs is gone in a round or two if nobody stops it. Old ones never run.
- **The Edge.** Somebody at 0 HP still stands and still fights. From there on one hit in four brings them down.
- **Fear** comes from critical hits and from friends who fall. At 10 they break, and their nature takes the turn, or they rise.
- **Long fights end by themselves**: from round 12 on whatever can run runs.

### Ground

The field is 12 hexes wide and 7 deep (`COLS`, `ROWS` in `board.rs`), for every fight. Until 13 it was 9 by 6, up to 16.1 only 8 by 5, and he said: "fields must always be much wider". Your people begin in the first four columns, the beasts from the eighth on, so there is ground behind and beside everybody. With twice the hexes everybody walks one hex farther and shoots one farther than before; without that a fight took a round more. Measured with `meter -- band`, 8 by 5 and then 12 by 7: careful wins 62 and 63%, clumsy 37 and 41%, rounds 4.7 and 5.0.

A new size needs: `SHAPE` in `board.rs`, `HEX` in `field.rs`, `NightsBoard` and the two numbers after it in `Solid.ush`, the first lines of `tools/solid/ground.py`, and a new save version, because a fight in a save has the old number of hexes.

Two kinds on every board: that of the land, and a second one drawn from the other three. People lose 3 where a beast loses 12.

| | a beast | one of yours |
| --- | --- | --- |
| rock, or a body in the way | 12 when pushed against it | 3 |
| thorns | 12 for each hex it walks or is pushed through. It goes round if it can | 3 |
| deep water | 12 when pushed in, and held for two turns. It puts out a fire | 3, and one turn |
| pit | gone, whatever its HP. Not the Elder: nothing moves it | climbs out, on the Edge |
| fire | burns: 12, once, when its turn begins | 3 |
| ice | slides on | slides on |

### Skills

Eighteen, six for each class. Everybody has the first of theirs and two more, and a fourth from the camp or a grave: never more than four buttons.

| Archer | Warden | Witch |
| --- | --- | --- |
| **Shoot**, Pin, Watch, Volley, Fire Arrow, Rope Arrow | **Hammer**, Heave, Roar, Stomp, Brace, Drag | **Moonfire**, Blaze, Dust, Switch, Frost, Hex |

### The twelve tricks

In code `Ruse`, because `Trick` is what beasts do. Each counts in one place in `fight.rs` or `mind.rs`, where its event is written. The book has a sentence for each that says how to do it (`Ruse::text`), and a tick on those you have done. When one has happened, its name, its picture (`icons/<name>`), the face of whoever did it and a line about what happened stand on the page. An accident counts.

| | what happens | the wood answers |
| --- | --- | --- |
| Landslide | an order of yours ends in a pit for a beast | Wings |
| Goad | a Boar charges a beast | Tusks |
| Avalanche | a Shellback's quake hits a beast | Tusks |
| Backfire | a Newt's blaze hits a beast | Tusks, Ember |
| Lullaby | a Moth's dust puts a beast to sleep | by what you hit it with |
| Domino | one push hurts three, or two and the last one falls | Wings |
| Pyre | a beast is moved onto a burning hex | Ember |
| Undertow | you hit a beast in the water | Wings |
| Sleepwalk | a sleeping beast is moved into a pit or the water | Wings |
| Sitting Duck | the second hit on a pinned one leaves it with half its HP or less | by what you hit it with |
| Feint | a beast walks through thorns to one of yours | Wings |
| Ambush | Watch ends the turn of a beast that had a trick in mind | Swift |

What each is worth, and how often it can be done: `meter -- possible`, `lost`, `best`. Five of the twelve win ten points or more of the fights that plain play loses (Landslide, Avalanche, Undertow, Backfire, Sleepwalk), three nine to ten. Ambush hardly ever happens by itself.

### How it is taught

He gave the fight 7 out of 10: "it has to explain EVERY mechanic, nothing can be understood." So nothing is secret any more. One thing at a time, by doing, and every number is read from the rules and never typed twice.

- **Seven lessons** (`rules/src/lesson.rs`, `src/lesson.rs`), small boards with the real rules, played before the first expedition. Edda, an old hunter, says what it is about, a pointer shows the click, and afterwards she says why. A wrong move sets the board up again. They never touch the expedition, and can be skipped, or played again from the title and the book.
- **The book** (`src/book.rs`), twelve chapters with everything. H or the question mark opens it on the page that fits, in a fight on what the mouse lies on. A test fails when a skill, gift, part or anything else has no place in it.
- **Slips** (`src/notes.rs`): whatever turns up for the first time explains itself once, one a turn, the most important first. The next order takes it away. Whoever has played a lesson doesn't get its slip.
- **Numbers say why**: "asleep x3", "12 thorns", "its own kind x3". A plain blow says nothing.
- **Under the mouse** every sign, thread, bar and small picture speaks in whole sentences (`tale` in `src/battle/signs.rs`), and a word like critical or the Edge is explained where it is used (`gloss` in `src/card.rs`).

### What went out with 15

- Speed, the bar with everybody's turn, waiting, beasts that act between yours.
- Critical hits from friends beside the target. Hidden wishes. Places dealt by the game.
- Tumble, Mark, Shield, Hammer Throw, Unname and Mirror: they belonged to no trick. Good quirks at birth, Left-handed, Night Eyes, Bell-deaf, Last of Nine.
- The lantern, oil, dark rooms: in the dark one can't see the signs, and the signs are the game. The three buttons of the camp. Black Water.
- The first room with an Elder that can't fall. Two of the six rooms. Three dead at once.

## What grows

| | on whom | from where |
| --- | --- | --- |
| 6 gifts | beasts | every body is born with one. A second is learned from what hurt it: arrows make it swift, blows give it a shell, pushes and ground wings, fire embers, poison venom, its own kind tusks |
| 8 wild things | beasts | by chance: at half its HP in a fight, at birth, or from a parent. Two heads, two hearts, glass, a giant |
| 36 parts | people | six bodies, six places. What lies on the ground after a fight. Sewn on for good |
| 18 skills | people | three from the start, one from the camp or a grave |
| 7 natures, 7 flaws | people | born with them. A nature also decides what they do when they break |
| 6 marks | people | from what happened to them, one for life |

**The night** (`wood.rs`): whoever lives and has met you is a night older. Whoever got away learns the answer to what hurt it most. **The Elder learns without having been there:** it takes the answer to what hurt the wood most since the last night. So what you show in the first two rooms is what the den can do. Mothers are those who got away first, then the oldest, and they look for a father who has the answer the wood needs. Young ones have their gift and perhaps their wild thing from a parent, and the page of the night shows from which. No body is ever more than a third of the wood.

**Parts that go together** (`Tie`): every part makes something, waits for something, or both. `goes` finds the pairs, and the page where you sew shows them, before you do.

## Is it fun, and is the idea true?

`meter` plays with bots (`rules/src/bot.rs`): `careful` looks at every order, `planner` thinks the orders of all three through before the first, `clumsy` errs like a person, `first` takes the first thing there is, `random` sews at random, `none` sews nothing.

On the field of 12 by 7 with the village, 27 December 2026, 200 winters and 200 first expeditions each (±3.5). The numbers move with the rules, so measure again before you trust them.

| question | measured |
| --- | --- |
| the Elder falls on the first expedition: planner, careful, clumsy | 76, 57, 43% |
| the Elder falls, over a whole winter | 75, 56, 33% |
| the last expedition is won | 72, 48, 27% |
| houses standing in spring | 2.8, 1.9, 0.6 |
| graves in spring | 2.0, 3.5, 5.4 |
| what thinking ahead is worth, on the field of 16 | 17.8 ±1.8 points. In version 15 it was 0 to 1.4, with a bot that thought less far |
| orders until a beast falls: planner, careful, clumsy | 3.3, 3.7, 4.4 |
| rounds a fight, orders an expedition | 4 to 5, about 42 |
| a hand that knows none of the twelve tricks, and all of them, on the field of 16 | 35, 59% |
| lost before the den (careful) | 4% |

What no bot can say: whether he sees that the Boar's thread ends on the Fox, and whether he starts a second one by himself.

## Tried and dropped

- **One hunter, forty nights, twenty hunts** (14): right numbers, no people. Nobody to be afraid for.
- **Children that can't be hurt by what killed their mother** (14): true to the idea, and a lock that needs a key. Now an answer halves, and it belongs to whoever got away.
- **Everything visible, nothing by chance** (14): a puzzle with one best answer three turns in four. Now there are odds, and you see them first.
- **An Elder that only looks at you in the first room** (15): a fight one can't win teaches nothing.
- **A bar with everybody's turn** (15): with your turns torn apart no order prepared the next one.
- **Items, levels, money**: what grows on somebody is all three.
- **Twelve tricks to find out by yourself** (16): he never knew that there was something to find.

## How to measure

In `rules/`, `cargo run --release --example`:

- `meter -- 1200 1 band signs possible lost best folk trios worth trips` how expeditions end, whether signs come true, and what every trick, mark and part is worth.
- `watch -- 7` one expedition as text, turn by turn.
- `saves -- <folder> <seed> <expeditions>` a save of every page, for pictures.

`cargo test --release` in `rules/` checks every skill, trick, part, quirk, nature, wild thing and ground. In the game, `cargo test --release` plays whole expeditions through the real pages by clicking only what is on them (`src/tests.rs`).

Change one thing at a time.
