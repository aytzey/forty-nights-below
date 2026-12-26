# Forty Nights Below 14 · design

The code in `rules/src` is the truth. The tables here are printed by `--example tables`, and a test fails when they are out of date.

## What it is

You are one hunter in one winter: twenty hunts in forty nights, to bring Mina home from the White Hart. You fight a pack on a small board where every blow is shown before it falls. Whoever you kill is born again with an answer to the way you killed it. So the wood you face in the third week is the wood you made in the first two.

**The one rule: what killed its parent can't hurt a child.** The one question it asks, every evening: what will I kill them with tomorrow, now that this stops working?

## The wheel

| killed by | child has | can't be hurt by | hurt double by | what it does | worn on a skill | worn as a coat |
| --- | --- | --- | --- | --- | --- | --- |
| Shot | Swift | Shot | Strike | Fast, and its blow follows you | Costs 1 AP less, once a turn | Your first 2 steps each turn are free |
| Strike | Tusks | Strike | Fire | Its blow throws you 1 hex | 1 more damage | Whoever hits you takes 3 |
| Slam | Shell | Slam | Kin | Can't be pushed or slammed. 2 more HP | Blocks 2 | Nothing moves you, and the first blow each turn hurts 2 less |
| Fire | Ember | Fire | Slam | Its blow sets the ground on fire | Sets the ground on fire | Fire can't hurt you, and your steps leave it behind |
| Kin | Wings | Kin | Shot | Crosses everything | Reaches 2 hexes farther | You cross water, thorns and beasts |
| Venom | Venom | Venom | nothing, it bursts | Spits 2 hexes farther and poisons | Poisons | Whoever ends the turn beside you is poisoned |

Every body has a trait of its own, and a child has at most one more that it learned. Every trait but venom has one way that hurts it double, and that makes one wheel: Shot, Strike, Fire, Slam, Kin, and back to Shot. The answer to the way you like is weak to the next way on the wheel. Two traits on one beast can close a way or open one: whoever is immune is immune, whatever the other trait says.

## A winter

1. **Home.** Wear, forge, buy, choose who walks with you. Look at what the wood has learned.
2. **Three roads**: a goal, a prize, sometimes a scene. Every fifth hunt has one road: an Elder. The twentieth is the White Hart.
3. **The hunt.** Go home whenever you like, but not from an Elder or the Hart. Only the goal gives the prize.
4. **The night in the wood.** Whoever lives is a night older and has children first. Every dead one's place goes to a child that knows how it died.
5. Perhaps a level (one of three cards), a relic (from an Elder), or a page of Mina's diary.

You may fall twice. The third time ends the winter. Whoever brought you down is old before its time.

- **Ages.** Born: base HP. Grown after 1 night: 2 more HP, 1 more bite, 1 more step, and the skill of its body. Old after 3: 5 more HP, 2 more bite, a wider reach.
- **The wood** feeds 3 beasts at first, 8 at the first Elder, 10 at the second and 12 at the end. One kind can be two thirds of it and no more. After that new ones come over the ridge, and they carry the answer too.
- **Elders.** The one that has lived longest. The first can't be hurt the way you like most, the later ones and the Hart not the two ways you like most. HP: 4 for every land, and 3 for every night the oldest of the wood has lived (at least 3). The Hart has 42 instead of the 4. So sparing everybody makes a mild winter with a terrible end.
- **When half its blood is gone** an Elder does one great thing of its body, marked a turn ahead (`elder.rs`).

## A turn

You have 3 AP and a step costs 1. A kill gives 1 AP back. Red hexes are hit at the end of the turn, whoever stands there. That is the heart of it: step aside, and they hit each other. Then the pack moves and marks again. Nothing is random, so the forecast is exact.

Whoever is pushed into rock or a body takes 2, and so does the body. Thorns, fire, deep water: 2. Water and stunning take away a blow. A pit takes the beast. On ice it slides on. After turn 6 the dark takes 2, then 4, then 6. When nobody is left standing, what you came for is yours.

| goal | text |
| --- | --- |
| Hunt the Alpha | Beat the crowned one. |
| Light the lanterns | Walk onto all three, or beat everybody. |
| Break the stones | Only a beast can break them. Make their blows land there. |
| Free the young one | Open the cage, or beat everybody. If it lives, it is yours. |
| Bring down the Elder | The oldest of the wood. What you do most can't hurt it. |
| Face the White Hart | It has seen all you do. Bring something new. |

**Boards** are 8 by 5: eight shapes, two sides up, and the land's own ground in them: thorns in the hollow, water in the grotto, ice in the frost, pits on the brink. The next valley always has another shape. A third of the later hunts has a scene: wind that moves everybody, a herd that clears a row, or a sleeper you don't want to wake.

| beast | HP | bite | steps | reach | own trait | skill when grown |
| --- | --- | --- | --- | --- | --- | --- |
| Ember fox | 4 | 1 | 3 | 1 | Swift | Pounce |
| Shellback | 7 | 4 | 1 | 1 | Shell | Quake |
| Moonmoth | 3 | 1 | 1 | 4 | Wings | Dust |
| Thornboar | 6 | 2 | 1 | 1 | Tusks | Charge |
| Mire toad | 5 | 2 | 1 | 1 | Venom | Tongue |
| Cinder newt | 5 | 2 | 1 | 1 | Ember | Blaze |
| White Hart | 24 | 3 | 3 | 1 | Tusks | Charge |

## Heroes, skills and cards

Lal has 7 HP, Boran 26, Saye 12. Level n costs 6 + 3n XP and gives 1 max HP. You have your attack, your own skill, and two places for what you learn from bodies you have killed.

| skill | from | AP | rests | range | damage | way | text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Shoot | Lal | 2 | no | 4 | 2 | Shot | Pushes 1 hex. Not at whoever is beside you. |
| Tumble | Lal | 1 | 3 | 2 | none |  | Leap 2 hexes, over anyone. |
| Hammer | Boran | 1 | no | 1 | 3 | Strike | Knocks it back until something stops it. |
| Heave | Boran | 1 | no | 1 | none |  | Throw a neighbour over your shoulder. It lands with a slam. |
| Moonfire | Saye | 2 | no | 4 | 2 | Fire | Pushes 1 hex. Whoever is beside it burns for 1 and is pushed too. |
| Switch | Saye | 1 | 2 | 4 | none |  | Trade places with a beast. It lands with a slam. |
| Pounce | Ember fox | 2 | 2 | 4 | 3 | Strike | Leap over a beast and strike it. |
| Quake | Shellback | 2 | 3 | 2 | 2 | Strike | Hits and pushes everyone within 2 hexes. |
| Dust | Moonmoth | 1 | 3 | 4 | none |  | Stuns a beast: it loses its blow. |
| Charge | Thornboar | 2 | 2 | 5 | 3 | Strike | Rush a straight line and push 2 hexes. |
| Tongue | Mire toad | 1 | 2 | 5 | 2 | Strike | Drag a beast to your side. It loses its blow. |
| Blaze | Cinder newt | 2 | 2 | 3 | 2 | Fire | Set a line of 3 hexes on fire for 2 turns. |

| boon | text |
| --- | --- |
| Stride | After your attack your next 2 steps are free. |
| Second Wind | A kill makes all your skills ready again. |
| Bulwark | End a turn without walking: block 5. |
| Landslide | Slams hurt 1 more. |
| Daze | Whoever is slammed is stunned. |
| Sleepwalk | 1 AP for every beast you stun. |
| Domino | A push runs on through everyone in the row. |
| Goad | Beasts hurt each other 2 more. |
| Rot | Your attack poisons. |
| Plague | Whoever dies poisons everyone beside it. |
| Wildfire | Fire leaps to beasts beside it. |
| Pyre | A beast that dies lights the ground around it. |

| relic | gives | takes |
| --- | --- | --- |
| Stag Tooth | Room for a third learned skill. | Learned skills rest a turn longer. |
| Iron Acorn | Every blow on you hurts 2 less. | A night at home heals nothing. |
| Silver Thread | Once a hunt you rise with half your HP. | 2 less max HP. |
| Star Mirror | Your skills do double damage. | Half your max HP. |
| Hunting Horn | Two beasts walk with you. | The others bring you nothing. |
| Moon Dial | 1 more AP every turn. | The dark comes a turn sooner. |

## Home

Every dead one leaves a part of what it had learned. Three parts make a piece for your hand (your attack), your charm (your other skills) or your coat. A goal brings 10 amber, a piece costs 30, a part 10 and sells for 2. The night heals a quarter. One beast walks with you and lends your attack its trait. Up to four more sleep in the den and bring something every night.

| tool | price | text |
| --- | --- | --- |
| Honey cake | 12 | Heals 5. |
| Moon salt | 14 | 2 more AP this turn. |
| Smoke jar | 14 | Stuns a beast and everyone beside it. |
| Fire pot | 16 | Sets a hex and all around it on fire. |
| Snare | 24 | Catches a beast with 3 HP or less. It is yours. |

## Is it fun, and is the idea true?

`tests/common/bot.rs` has the bots. `Human` misjudges and takes the first good thing. `Think` plays well and prepares at home for what the wood has learned. The others try one thing: like one way, avoid the fast ones, never attack, never walk, always go home.

| question | wanted | measured |
| --- | --- | --- |
| human bot wins (768 winters) | 45 to 60% | 56% (Lal 59, Boran 47, Saye 61) |
| careful bot wins (192) | 75 to 90% | 87% (Lal 96, Boran 73, Saye 92) |
| careful bot that takes what comes at home | less | 73% |
| human bot, children learn nothing | 25 points more | 92% |
| human bot dies at Elder 1, 2, 3, Hart | first under 25% | 16, 32, 33, 38% |
| middle hunts: turned back, dead | 10 to 20% | 7%, 0% |
| fast ones for an archer who avoids them, hunts 6 and 10 | 60% | 62%, 59% (a careful hunter: 20%) |
| answer to a liked way, against somebody else | 1.5 times | Kin 1.6, Slam 1.9, Venom 2.7, Fire 3.7, Strike 5, Shot 10 times |
| like one way ten hunts, or turn after five | turning better | 19% less HP lost, deaths 4.3% instead of 5.1% |
| always goes home, never attacks | no way to win | 5%, 0% |
| plays well but never walks | much worse | 55%, against 73% for one who walks |
| turns with a second plan as good as the best (within 2 HP) | most | 24%, first turns 42% |
| kills and turns in a hunt | | 7.7 in 5.9 turns |

By hand, seven fights, three of them only for their first turns. The best turns were puzzles of order: four kills on the brink, where each venomous one bursts on you, or leading a toad into the Hart's own stamp. The dull ones: waiting for the pack to come on turn 1, a last lone fox, and the walk to a lantern with nobody left. The last one is gone.

**What is still weak.**
- Three turns in four have one best plan. The good ones are a puzzle more than a choice.
- Standing still works too often. The pack comes to you, and only goals make you walk.
- Middle hunts seldom hurt a good player. The Elders do.
- Against Elders and the Hart, two thirds of the HP you lose go to the dark. Their blows can be stepped out of, so what kills you is the time that takes.
- Turning pays clearly when the new way is in your own kit (Boran from Strike to Fire halves the loss) and not when you have no gear for it (Lal from Shot to Strike).

## Tried and dropped

- **Half damage instead of none** for a child: too little to change what you do.
- **Weak spots in two short circles**: harder to keep in mind. One wheel is one thing to learn.
- **Two answers for the first Elder**: a coin flip on whether your hero still had a way.
- **A flat Elder**: leaving everything alive won up to 75% of the winters. Now its HP grow with the oldest beast.
- **Whoever never got to you learns venom**, and **the rarer parent gives the body**: rules nobody could see. The archer's fast pack got clearer without them.
- **At least three kinds in the wood**: the third kind was one beast, and boards were full of Shellbacks. Now it is a share.
- **An Elder's bite follows you**: it changed nothing, a child in the way takes it.
- **Longer nights for Elders**, **a push of 2 for Shoot**, **one more beast from the start**: no gain in the numbers.
- **Free walks when nobody is left**: two exceptions for a dull turn. Now the hunt is over.
- Before 14: balance, finish or spare, tales, names for deeds, houses. All gone.

A trap worth knowing: four of the eight shapes failed their own fairness check, two of them always, and the game quietly made bare fields. Fixing that doubled the turns with a second good plan. `every_board_is_fair` watches that now.

## How to measure

`cargo test --release` in `rules/` takes about 15 seconds and checks all of this coarsely. For numbers, `cargo run --release -p nights-rules --example`:

- `meter -- 192 human think` wins, deaths, kills, what hurt you. Bots: human think rash still hstill shy coward rush rooted blind, and shot, strike2 and so on.
- `style -- 72` what the packs of each habit look like. `turn -- 144` stay or turn.
- `worth -- 96 human boon+skill+relic+item+tool` winters that start with it against winters that don't.
- `plans -- 12` how many good plans a turn has. `hand -- <save> …` a fight by hand in a terminal.
- `stage -- <folder>` saves for every page of the game. `tables` the tables above.

100 winters are good to about 5 points either way. Change one thing at a time.
