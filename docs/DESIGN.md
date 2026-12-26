# Forty Nights Below 14 · design

The code in `rules/src` is the truth. The tables here are printed by `--example tables`, and a test fails when they are out of date.

## What it is

You are one hunter in one winter: twenty hunts in forty nights, to bring Mina home from the White Hart. You fight a pack on a small board where every blow is shown before it falls. Whoever you kill is born again with an answer to what you did to it. So the wood you face in the third week is the wood you made in the first two.

**The one rule: the last thing you did to its parent can't hurt a child.** The one question it asks, every evening: what will I kill them with tomorrow, now that this stops working?

## The wheel

| killed by | child has | can't be hurt by | hurt double by | what it does | worn on a skill | worn as a coat |
| --- | --- | --- | --- | --- | --- | --- |
| Shot | Swift | Shot | Strike | Fast, and its blow follows you | Costs a flame less, once a turn | Your first 2 steps each turn are free |
| Strike | Tusks | Strike | Fire | Its blow throws you 1 hex | 1 more damage | Whoever hits you takes 3 first. The dead don't hit |
| Slam | Shell | Slam | Kin | Can't be pushed or slammed. 2 more HP | Blocks 3 | Nothing moves you, and the first blow each turn hurts 2 less |
| Fire | Ember | Fire | Slam | Its blow sets the ground on fire | Sets the ground on fire | Fire can't hurt you, and your steps leave it behind |
| Kin | Wings | Kin | Shot | Crosses everything | Reaches 2 hexes farther | You cross water, thorns and beasts |
| Venom | Venom | Venom | nothing, it bursts | Spits 2 hexes farther and poisons | Poisons | Whoever ends the turn within 2 hexes of you is poisoned |

Every body has a trait of its own. A child has one more, the answer to your hand, and what its mother had learned comes on top. The dead one's child learns the last thing **you** did to it, whatever finished it off. If you never touched it, it learns what did.

Every trait but venom has one way that hurts it double, and that makes one wheel: Shot, Strike, Fire, Slam, Kin, and back to Shot. The answer to the way you like is weak to the next way on the wheel. With two traits immune wins: whoever can't be hurt can't be hurt, whatever the other trait says. What can't hurt a beast can't push it either, but fire under it and poison in it still work. That is the way out when your own hand is closed.

## A winter

1. **Home.** Wear, forge, buy, choose who walks with you. Look at what the wood has learned.
2. **Three roads**: a goal, a prize, sometimes a scene. Every fifth hunt has one road: an Elder. The twentieth is the White Hart.
3. **The hunt.** The way home opens when you have what you came for. Staying longer is greed: XP and parts for blood.
4. **The night in the wood.** Whoever lives is a night older and has children. Every dead one's place goes to a child that knows how it died.
5. Perhaps a level (one of three cards), a relic (from an Elder), or a page of Mina's diary.

You may fall twice. The third time ends the winter. Whoever brought you down is old at once. Nobody else grows older that night, so that one fall doesn't bring the next.

- **Ages.** Born: base HP. Grown after 1 night: 2 more HP, 1 more bite, 1 more step, and the skill of its body. Old after 3: 4 more HP, 2 more bite, a wider reach.
- **The wood** feeds 3 beasts at first, 6 at the first Elder, 12 at the second and 16 at the end. It grows harder by more beasts, not by more HP. At most 7 stand against you, and at the end of turn 3 the rest step out. One kind can be two thirds of the wood and no more. A child has a mother among those who live. When there is none, the dead one's own cub takes its place, and when its kind has its share somebody new comes over the ridge. All of them carry the answer.
- **Elders.** The one that has lived longest. What you do most can't hurt it. Nothing stuns it either, or it would never get to do anything. Its HP: 13, 27 and 41, and more when the oldest of the wood has lived longer than 3 nights. When half its blood is gone it does one great thing of its body, marked a turn ahead (`elder.rs`). Until then it can't fall.
- **The White Hart** has nothing of its own. All it has it has from you: the two ways you used most can't hurt it. 89 HP, a night of ten turns, and its great deed comes every other turn, with one safe place: right beside it.

## A turn

You have 3 flames (AP) and a step costs 1. A kill gives 1 back. Red hexes are hit at the end of the turn, whoever stands there. That is the heart of it: step aside, and they hit each other. Then the pack moves and marks again. Nothing is random, so the forecast is exact.

Whoever is pushed into rock or a body takes 2, and so does the body. Thorns, fire, deep water: 2. Water and stunning take away a blow. A pit takes the beast. On ice it slides on. After turn 8 the dark takes 2 every turn. When nobody is left standing, what you came for is yours.

| goal | text |
| --- | --- |
| Hunt the Alpha | Beat the crowned one. |
| Light the lanterns | Walk onto all three, or beat everybody. |
| Break the stones | Make their blows land there, or beat everybody. |
| Free the young one | Open the cage, or beat everybody. If it lives, it is yours. |
| Bring down the Elder | The oldest of the wood. What you do most can't hurt it, and nothing stuns it. |
| Face the White Hart | It has seen all you do. Bring something new. |

**Boards** are 8 by 5: eight shapes, two sides up, and the land's own ground in them: thorns in the hollow, water in the grotto, ice in the frost, pits on the brink. The next valley always has another shape. A third of the later hunts has a scene: wind that moves everybody, a herd that clears a row, or a sleeper you don't want to wake.

**The first hunt** (`Fight::opening`) teaches it all without a word. Three beasts: one your own attack can't hurt, a Shellback with a big slow blow, and the crowned one, who takes double from you. You stand between the first two. Attack, and you get nowhere. Step aside, and the first two hit each other. Then the crowned one comes and falls in one or two hits.

| beast | HP | bite | steps | reach | own trait | skill when grown |
| --- | --- | --- | --- | --- | --- | --- |
| Ember fox | 4 | 2 | 3 | 1 | Swift | Pounce |
| Shellback | 7 | 5 | 1 | 1 | Shell | Quake |
| Moonmoth | 3 | 2 | 1 | 4 | Wings | Dust |
| Thornboar | 6 | 3 | 1 | 1 | Tusks | Charge |
| Mire toad | 5 | 3 | 1 | 1 | Venom | Tongue |
| Cinder newt | 5 | 3 | 1 | 1 | Ember | Blaze |
| White Hart | 24 | 5 | 3 | 1 | none of its own | Charge |

## Heroes, skills and cards

Lal has 11 HP, Boran 30, Saye 15. Level n costs 5 + 5n XP and gives 1 max HP. Every beast is worth 1 XP, young or old, a crowned one 3, a goal 3. You have your attack, your own skill, and two places for what you learn from bodies you have killed. Every hero has two ways from the first night: Lal the bow and the knife, Boran the hammer and the throw, Saye the fire and the trade.

| skill | from | AP | rests | range | damage | way | text |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Shoot | Lal | 2 | no | 4 | 2 | Shot | Pushes 1 hex. Not at whoever is beside you. |
| Tumble | Lal | 1 | 2 | 2 | 2 | Strike | Leap 2 hexes. Your knife hits whoever you leap over. |
| Hammer | Boran | 1 | no | 1 | 3 | Strike | Knocks it back until something stops it. |
| Heave | Boran | 1 | no | 1 | none |  | Throw a neighbour over your shoulder. It lands with a slam. |
| Moonfire | Saye | 2 | no | 4 | 2 | Fire | Pushes 1 hex. Whoever is beside it burns for 1 and is pushed too. |
| Switch | Saye | 1 | no | 3 | none |  | Trade places with a beast. It lands with a slam. |
| Pounce | Ember fox | 2 | 2 | 4 | 3 | Strike | Leap over a beast and strike it. |
| Quake | Shellback | 2 | 3 | 2 | 2 | Strike | Hits and pushes everyone around you. |
| Dust | Moonmoth | 1 | 3 | 4 | none |  | Stuns a beast: it loses its blow. |
| Charge | Thornboar | 2 | 2 | 5 | 3 | Strike | Rush a straight line and push 2 hexes. |
| Tongue | Mire toad | 1 | 2 | 5 | 3 | Strike | Drag a beast to your side. It loses its blow. |
| Blaze | Cinder newt | 2 | 2 | 3 | 2 | Fire | Set a line of 3 hexes on fire for 2 turns. |

| boon | text |
| --- | --- |
| Stride | After your attack your steps are free this turn. |
| Second Wind | A kill makes all your skills ready again. |
| Shield Walk | Every step you walk blocks 2 this turn. |
| Landslide | Slams hurt 2 more. |
| Daze | Whoever is slammed is stunned. |
| Nightmare | Whoever is stunned takes double damage. |
| Domino | You push 1 hex farther, and through everyone in the row. |
| Goad | Beasts strike without care, and hurt each other double. |
| Rot | Your attack poisons. |
| Plague | Whoever dies poisons everyone beside it. |
| Wildfire | Fire leaps to beasts beside it. |
| Pyre | A beast that dies bursts into flames, and burns everyone beside it. |

| relic | gives | takes |
| --- | --- | --- |
| Iron Acorn | Every blow on you hurts 2 less. | A night at home heals nothing. |
| Silver Thread | Once a hunt, whatever kills you heals you. | 2 less max HP. |
| Star Mirror | Your skills do double damage. | Half your max HP. |
| Hunting Horn | Two beasts walk with you. Sending them is free. | The others bring you nothing. |
| Moon Dial | One more flame every turn. | The dark comes a turn sooner. |

## Home

Every dead one leaves a part of what it had learned. Three parts make a piece for your hand (your attack), your charm (your other skills) or your coat. A goal brings 10 amber, a piece costs 30, a part 10 and sells for 2. The night heals a quarter. One beast walks with you and lends your attack its trait. Up to four more sleep in the den and bring something every night. When a fifth comes, whoever slept there longest goes back to the wood.

| tool | price | text |
| --- | --- | --- |
| Honey cake | 12 | Heals 5. |
| Fire pot | 16 | Burns everyone in a hex and around it, and the ground. |
| Snare | 24 | Catches a beast with 5 HP or less. It is yours. |

## Is it fun, and is the idea true?

`tests/common/bot.rs` has the bots. `human` misjudges and takes the first good thing. `think` plays well and prepares at home for what the wood has learned. `rash` fights as well but takes what comes at home. `habit` is `rash` reaching for the way of its first attack whenever it can. 384 winters each, so good to about 5 points for one hero.

| question | wanted | measured | Lal, Boran, Saye |
| --- | --- | --- | --- |
| human wins (768) | 45 to 60%, each 40 to 62 | 54% | 59, 53, 51 |
| think wins | 80 to 93% | 96% | 97, 94, 96 |
| human, children learn nothing | 25 points easier | 96% | 97, 94, 96 |
| rash wins (768) | | 78% | 81, 72, 82 |
| **habit wins** (768) | 20 points less than rash | 54% | 54, 46, 62 |
| a habit that turns to the next way after every Elder | better than staying | 63% | 60, 64, 66 |
| never notices what a child has learned | under a third | 0% | |
| human falls: hunts 2 to 4, ordinary, Elders, Hart | 5 to 12 ordinary, 10 to 18, 12 to 22, 25 to 35 | 1, 5, 12, 16, 13, 30% | |
| HP lost to the dark | at most a third | 25% | |
| the archer who avoids the fast and shoots the slow | meets 60% fast, wins 40 to 55% | 70% fast; wins 37% as she is, 68% when she dresses for them | |
| never leaves its hex, never attacks, never looks at the red | no way to win | 0% each | |
| turns 4 to 6 with a second plan as good as the best (4 HP) | more | 26%, was 19% | |
| a winter that starts with one more boon, relic, skill or tool | 4 points more | relics +5 to +11, boons +2 to +15, skills +1 to +14, tools +3 to +7. Dust, Goad, Daze and the Snare are the weak ones | |

By hand, from saves: the first hunt with every hero, a second hunt, a hunt of the third week, two first Elders, and the Hart with Saye to the end.

- **The first hunt** is a trick you can see. Boran ends it in two turns, the others in three, and nobody by hitting what stands beside them.
- **The second hunt** already asked for something else: fire was closed on three of four, the goal needed the Shellback's own blow, and changing places with a moth killed it and put the stone in the way.
- **An Elder** trampled two of its own and Lal's newt before her knife and a line of fire brought it down in the sixth turn. In between it reared, and rocks cut the valley in two. Saye's fell in the second: she stepped aside, and it charged into the wall behind her.
- **The Hart** came with a wood that could only be Saye's: wings, shells and embers, nothing that burns and nobody who would hurt a friend. One hit too many before it reared cost 7 HP. She won on her last life with 6 HP left, by trading places with it. It was close, and she could count it out beforehand.

**What is still weak.**

- Three turns in four have one best plan. The good ones are a puzzle more than a choice.
- Saye's trade costs 1 AP and never rests, so her best turn is sometimes the same trade three times over.
- One hero's Elder can be much easier than another's: what an old boar can't take, an old moth can.
- Whoever falls in an ordinary hunt falls more often in the next one, too. Healing her fully and keeping the pack young that night hardly changed it.
- Against the Hart the dark takes a third or more of what you lose. Over the whole winter it is a quarter.

## Tried and dropped

- **Half damage instead of none** for a child: too little to change what you do.
- **A flat Elder**: leaving everything alive won up to 75% of the winters. Now its HP grow with the oldest beast.
- **More HP for Elders** as the way to make them harder: it feeds the dark, not the fight. Bites and numbers do the work.
- **More XP for old beasts**: whoever was ahead ran away with it, and a careful winter was all but safe (98%).
- **Whoever never got to you learns venom**, and **the rarer parent gives the body**: rules nobody could see. The archer's fast pack got clearer without them.
- **A leap without a knife** for Lal: with one way to hurt she had nothing to change to and won 21%.
- **Rest for Saye's trade**: her second way was closed every other turn, and habit was nearly as good as sense.
- **Moths that keep as far away as they can**: for Boran that was a walk, not a fight. Two hexes are enough.
- **Elders you can stun**: with the right card Boran could throw the Hart over his shoulder turn after turn, and it never got to strike.
- **Cards that only add a little** (free steps, 1 more damage, fire that comes a turn late): nobody would have noticed them. Now each one changes what you try.
- Before 14: balance, finish or spare, tales, names for deeds, houses, salt, smoke, the Stag Tooth, the way home at any time. All gone.

A trap worth knowing: four of the eight shapes failed their own fairness check, two of them always, and the game quietly made bare fields. `every_board_is_fair` watches that now.

## How to measure

`cargo test --release` in `rules/` takes 15 to 25 seconds and checks the idea for every hero, coarsely. For numbers, `cargo run --release -p nights-rules --example`:

- `meter -- 192 human think` a line for every bot: wins, falls, what hurt you. `long` tells more, `Saye` measures one hero. Bots: human hstill think rash habit turner shy naive blind rooted rush, and shot, strike2 and so on.
- `worth -- 288 human boon+skill+relic+item+tool Horn Rot` winters that start with it against winters that don't.
- `style -- 72` what the packs of each habit look like. `plans -- 12` how many good plans a turn has.
- `hand -- <save> …` a fight by hand in a terminal. `stage -- <folder>` saves for every page of the game. `tables` the tables above.

Change one thing at a time.
