# Forty Nights Below 12 · design

**What you leave alive comes back stronger, and it has children.** Everything in the game serves that sentence. If a rule doesn't change who lives, who breeds or how you face them, it isn't in the game.

Four ideas carry a winter:

1. **What eats, grows.** A hunter that eats a moon-hare evolves in front of you, in the middle of the fight.
2. **Break its balance, then hit.** Your own hits are light. The next hit on a hunter that has just lost its balance counts double.
3. **The brood is yours.** You choose the parents of the night's child. It walks with you, or it goes home and works for the village.
4. **Everything sets something in motion.** What you do in one valley waits for you in a later one, and you can read on the map where.

## The story

The village stands on the antlers of the White Hart, which sleeps through every winter. Mina rings the bell for it. This winter the bell fell silent, Mina went down to look, and the Hart sinks deeper every night. In forty nights the dark reaches the doors. Four pictures tell it before the first winter, then you choose who goes, and Edda, Orrin, Tamsin and Bly see you off at the stairs: each says what they do up here and what you can do for them. Edda gives you Mina's notebook. The rest is in Mina's diary, eight pages that lie at the end of some trips and with the Elders. Pages you have read stay read in the next winter.

## How you learn it

`src/notes.rs` is Mina's notebook. One line at a time, on a strip of its paper, with an arrow at what it is about. A line comes when it matters: the red hex under you, where to step, why you end the turn, the crown, the first hit, your beast, the second skill, the moons, every goal and every room at home once. Lines with a double arrow go on with a click, the others wait until you have done it. What you know is in `Save::learnt`. "Show me again" on the page How to play forgets it all and tells the story once more.

A test plays 120 first valleys and does only what the notebook says: it learns everything and never falls. Lal's first shell has a third less HP for that.

## The loop

**Story, hero, first valley, then home.** From there on:

1. **The village.** Hear what happened while you were away, send beasts on errands, sell, buy, forge, build, dress.
2. **A way down**, 1 of 3. You know the prize at its end, who lives there and what waits before you leave.
3. **The trip**, 2 to 4 stops, a night each, on a map with branches. After any stop you may go on or go home. The way home takes a night and heals you.
4. Back to the village, with everything in your sack.

An Elder waits on nights 10, 20 and 30, the White Hart on 40. A winter has about 20 valleys in 12 trips. Nothing in it is laid out in advance: lands, maps, boards, packs, gear, prices, orders, errands and deals are drawn from the seed and from what you did.

| Stop | |
| --- | --- |
| Valley | one goal, one pack. You never have to kill to reach the goal |
| Lair | a crowned leader two levels up, double amber, 3 XP more. Every trip ends in one |
| A strange light | a tale with two ways to end it, or somebody with two deals |
| The Tinker | four things for sale, and he buys |
| A fire | sleep (half your HP), train your beast (1 level) or keep watch (4 XP) |
| A cache | a chest without a fight |

**Farther from home they are stronger**, a level a stop (two after the first Elder), and there is more to find.

**The sack is at risk.** Amber, parts and gear found on a trip are yours once you are home. Fall, and the sack is gone: whoever brought you down keeps its best piece and wears it on the board. Win it back and it has one more line.

## What you do comes back

After every valley one thing you did there is drawn and put on a stop ahead, with its reason in words:

| What you did | What waits |
| --- | --- |
| spared somebody | it fights beside you |
| finished somebody | its child, parent or sibling waits, a level up. Mostly this, if it has any |
| fell | the one who beat you, with your best piece |
| carried the Seed home | hares everywhere |
| broke the stones | springs burst every turn |
| outran the dark, or let the fire die | the dark comes early |
| kept the fire, opened the cage | more chests |
| lit the lanterns | the dark comes late |
| beat the leader | a hunter fewer |

Each land also has a mood of its own this winter, and 4 of the 6 bodies live there.

## The village

| House | I (40 amber) | II (100) | III (200) |
| --- | --- | --- | --- |
| **Den**, Bly | 3 beds | 5 beds | 8 beds |
| **Market**, Tamsin | 4 things for sale | 6, better prices | 8, best prices |
| **Forge**, Orrin | gear with 1 line | 2 lines | 3 lines |
| **Bell Tower**, Edda | the dark comes a turn later | a fall costs a night less | Elders a third weaker |

The Den and the Market stand from the start, the other two are ruins.

**Errands.** A beast in the Den can go out for amber, gear, parts, two more chests on your next trip, a third off the next Elder's HP, or for what was stolen from you. The card shows its chance: 100 less the risk, 25 more if its blood fits, 5 for every level above the pack. Brave ones do better at dangerous errands, greedy ones bring more amber, sly ones are never caught, restless ones are back sooner, curious ones often bring a second thing. If it goes wrong it limps home or lands in a cage. Its rescue is then one of your ways down for 9 nights. After that it hunts with them.

**Market.** New stock and new prices whenever you come home. Every piece you sell of a blood makes the next one cheaper, and the village wants different things each time. What you sell stays on the shelf at the same price until you leave. Orders ask for parts, for a beast or for a goal, and pay in amber or gear.

**Forge.** Two parts of a blood and a fee: choose 1 of 3 pieces.

**It moves.** Edda, Orrin, Tamsin and Bly work, walk and visit each other on the platforms. Beasts of the Den play, chase and sleep there. You climb the stairs when you come home, and who comes back from an errand climbs them after you and says what it brought. A house you pay for goes up in front of you. None of it is a rule: `src/town.rs` only shows what the rules know.

## The first evenings

**Mina's beast** is in the first valley, a young one of any body, in her yellow scarf. The others hunt it and you. It follows you home, won or lost, and if you fall it drags you up the stairs. It always finds the way back from an errand, can't be given away and knows where Mina has been: the diary trips are there because it smells her.

Then five small wishes, one at a time, in the corner of the village:

1. Edda opens Mina's chest. Take 1 of 3 pieces, you wear it at once.
2. Bly sends Mina's beast to dig: one night, 30 amber, nothing can go wrong.
3. Orrin wants a roof. The amber is enough for the Forge, always.
4. Tamsin gives you two parts of a kind.
5. Orrin makes your first piece for nothing.

## The people

Everybody has a story in four scenes, and trust from 0 to 3 that opens the next one. One story a night. Every scene has two answers, and what they bring stands beside them: trust, or a thing. The end lasts for this winter:

| | Trusts whoever | One end | The other |
| --- | --- | --- | --- |
| **Edda** | brings a page of Mina's | the dark comes a turn later | a fall costs one night |
| **Orrin** | builds | the Hart has a third less HP | he asks no amber for his work |
| **Tamsin** | buys | you get 3 nights back | the market costs half |
| **Bly** | spares two on one trip | your beasts never limp | a grown beast with two gifts |

Filling an order earns trust too, one step a trip for each of them.

**Every return has something new.** Two people call out when you come up, one after a night at home. The line that fits best what happened wins, and none comes back until all that fit have been said. `LINES` in `rules/src/folk.rs` has 188. What they said, how far their stories went and how last winter ended stays in the save (`Save.past`): the scenes you know aren't told again, only the end is asked every winter.

## Gear and tools

A piece has a slot (hand, coat, charm), one of 6 bloods, and 1 to 4 lines out of 19. Two pieces of one blood lend its gift to your attack, three lend it to every skill. So a fox bracer and a fox charm make Shoot cost 1 AP less, and a venomous beast at your side adds poison on top. Pieces remember who found, forged or stole them.

Three pockets hold single-use tools that cost no AP: honey cake (a third of your HP), moon salt (2 AP), smoke jar (stuns), fire pot (a hex and all around it), hare bait (a hare where you want it), lamp oil (2 turns of light). They refill from home when you leave.

Chests stand on the boards, off the straight way. Walk onto one and it is in your sack.

## Falling

**A fall isn't the end.** It costs the sack and 3 nights, the first one only 1 night, and you wake at home. Nights that are no longer there before an Elder are paid in its levels, 1 for every 2. Whoever brought you down gains a level and is worth 4 more XP. Only the Hart ends a winter, one way or the other.

## A turn

You have **4 action points (AP)**. A step costs 1, and 1 more when you leave a hunter's side. Skills cost 1 or 2 and some rest for a few turns.

**Every hunter shows its next blow a turn ahead**, as red hexes on the ground. When you end your turn:

1. All marked blows land, fastest hunter first, on whoever stands there: you, the fire, a stone, your beast, a hare or another hunter.
2. The hunters move and mark their next blows.

**A blow belongs to its hunter.** Push the hunter, throw it or trade places with it, and its red hexes move along. A line stops at the first body in it. So a turn is a small puzzle: who stands where when the night comes?

Nothing in a fight is random, so the game shows where an action leads before you take it. Hover over a hex or a target and you see the AP, the harm, where everyone lands and what tonight will bring. Rest the cursor on **End turn** (or hold Tab) and you see your next turn: where they will stand and what they will mark.

**Dark.** A valley has 6 turns. After that you lose 4 HP at the end of a turn, then 8, then 12. When no hunter is left standing the dark holds off and walking is free.

### What eats, grows

A **moon-hare** sits on the board and never moves; when it is gone another comes. If a blow lands on it, that hunter eats: it is healed to full and grows an age. A young one evolves and learns its skill, an evolved one becomes old, an old one only heals. You see it coming a turn ahead: the hare is on a red hex and the hunter says "evolves".

You can push the hunter away, stand in the line, stun it, or let another hunter take the blow. Your own beast eats too, and keeps the age. A hare alive at the end is worth 1 XP.

### Break its balance, then hit

A hunter stands **open** until the end of your next turn when it was driven into something solid, stunned, thrown, or hit by another beast. A golden ring lies under it. Your next hit on it counts **double** and closes it.

So the pack does the first half of your work if you place it well, and you do the second.

## Your beast

One hunter can walk with you: a child born last night, the young one from a cage, somebody from the Den or a blood from the Grove. Taking a new one sends the old one home, or below if no bed is free.

- **Its gifts go on your own attack.** A winged beast makes Shoot reach farther, a venomous one makes it poison.
- **Send** it anywhere within its reach for 1 AP, once a turn. It marks its best blow there and strikes with everyone else at night. It never aims at you.
- Unsent, it stays where it is and strikes nobody. You can walk past it, but not stop on it.
- At 0 HP it limps home and starts the next valley with half its HP.

## Their lives

Every hunter keeps a life: what really happened to it, night by night (`rules/src/life.rs`). Click a beast twice in the Den, or right click anybody anywhere, and the book opens at its page. Nothing in it is made up: a test replays 160 random winters and checks every entry.

A beast has **0 to 3 hearts** for you. There is no other number.

- Come home from a trip together, both on your feet: a heart. Pet one beast on each visit: a heart. Spare it, or get it out of a cage: a heart.
- It loses one when it goes down, or when it has to watch you finish its family. The verdict page says so before you choose. Left in a cage it loses all of them.
- **Three hearts:** once a trip it throws itself in front of the blow that would end you. You keep 1 HP, it limps home and wears the scar for good. The forecast shows it.
- **No heart:** sent on an errand it does the work and never comes home. The card shows it.

Family and friends (whoever fought or worked side by side) sleep next to each other in the Den, rivals (one had to stay home for the other) lie apart. Bly says what went on, two lines a night.

**They speak** (`rules/src/say.rs`): one bubble a turn at most, no line twice in a winter, and never over a red hex. Speech has its own dice, so it changes nothing else.

**The stones:** the three best lives of a winter get a stone in the Grove, with one sentence.

## Hunters

A hunter is a **body**, a **level** and up to two **gifts**.

| Body | HP / attack / speed | Young blow | From level 4 |
| --- | --- | --- | --- |
| Ember fox | 14 / 5 / 5 | the 2 hexes in front | **Pounce**: leaps up to 3 hexes and rakes 3 |
| Shellback | 25 / 5 / 3 | the 2 hexes in front | **Quake**: every hex around it |
| Moonmoth | 11 / 4 / 4, flies | a shot, 4 hexes. It follows you; a rock or a body stops it | **Dust**: 5 hexes. Costs you 1 AP, or stuns a hunter |
| Thornboar | 20 / 6 / 4 | the 2 hexes in front | **Charge**: a line of 5, pushes 2. If it hits nobody it stuns itself |
| Mire toad | 18 / 5 / 3 | the 2 hexes in front | **Tongue**: a line of 4, drags what it hits to its side |
| Cinder newt | 17 / 5 / 4 | the 2 hexes in front | **Blaze**: a line of 3 that keeps burning for 2 turns |

**Levels.** Each level adds 55% of the first level's HP and 1.2 attack. At **level 4** a hunter evolves and learns its skill, at **level 14** it is old: the skill reaches 1 hex farther. A hare is worth one age at any level.

| Gift | From | On a hunter | On your skill |
| --- | --- | --- | --- |
| Swift | fox | moves 2 hexes farther | first use each turn costs 1 AP less |
| Shell | shellback | takes 2 less from every hit | blocks 3 |
| Wings | moth | crosses rock, water and thorns | reaches 2 hexes farther (Quake 1) |
| Tusks | boar | hits push 1 hex and hurt 2 more | 2 more damage, pushes 1 more |
| Venom | toad | hits poison: 2 HP a turn for 2 turns | poisons |
| Ember | newt | hits leave the ground burning | sets the ground on fire |

## Finish or spare

At 0 HP a hunter kneels. You choose:

- **Finish.** XP: 5 for a young hunter, 6 for an evolved one, 7 for an old one. Double for blood you once let live, 4 more for one that brought you down. Its line ends.
- **Spare.** You learn its skill, with its gifts. It takes root in the Grove, it may be a parent tonight, and it will be back. **The first one you spare in a region becomes that region's Elder**, wherever it has been since. If it has nothing new to teach, you heal 3.

You have room for one learned skill, for two after the first Elder. Skills grow with you, at levels 4 and 7.

## What the night breeds

One child a night.

- **You spared somebody:** you choose both parents. The first must be one you spared and gives the body. The second is anybody alive, your own beast, or a stranger passing through, and gives the gift.
- **You spared nobody:** the two that hurt you most have it, and you only watch. It runs with the pack.
- **Nobody is alive:** no child. Wild hunters move in.

Close family never have a child together. The child keeps the gift its first parent already wears, so blood with two gifts takes two generations. A child of those you spared walks with you or goes home to the Den. Without a free bed it runs with the pack.

The next pack is the child first, then those you spared, then whoever hurt you most. No body fills more than half of it. Wild hunters take the empty places. Packs have 3 hunters on nights 1 to 5, 4 to night 10, 5 to night 25 and 6 from then on.

## Growing

Levels cost 3, 4, 6, 11, 19, 30, 44, 61, 81, 104 and 130 XP. Each gives 4 max HP, 1 damage and a **boon**. Reaching a goal gives 3 XP, 6 in a lair or against an Elder, and heals an eighth of your max HP.

**Boons come from the blood you met.** Each card shows whose it is. The first of a blood opens the other two; the third also needs 3 bloods of that body in the Grove, unless nothing else is left.

| Blood | First | Second | Third |
| --- | --- | --- | --- |
| Fox | **Stride**: after your attack your next step is free, once a turn | **Feint**: the first hunter each turn that hits nobody is stunned | **Second Wind**: when a hunter kneels, 2 AP and all skills are ready |
| Shellback | **Bulwark**: end a turn without walking and block 6 | **Thorn Hide**: what you block, its hunter takes | **Landslide**: your attack adds all your block and spends it |
| Moth | **Daze**: a crash stuns everyone in it | **Nightmare**: hits on open hunters count triple | **Sleepwalk**: 1 AP for every hunter you stun |
| Boar | **Avalanche**: crashes hurt twice as much | **Domino**: a push runs on through everyone in the row | **Goad**: once a turn, a hunter you move strikes at once |
| Toad | **Rot**: your attack poisons, 2 a turn, it adds up and stays | **Plague**: when a hunter kneels, its poison jumps to those near it | **Fever**: poisoned hunters go for whoever is closest |
| Newt | **Cinder Trail**: fire can't hurt you, and your steps burn behind you | **Wildfire**: fire leaps to hunters beside it | **Pyre**: a kneeling hunter lights the ground around it |

**Relics only come from Elders**, 1 of 3. Each gives and takes:

| Relic | Gives | Takes | In the Grove from |
| --- | --- | --- | --- |
| Thorn Coat | whoever hits you takes the same | you can't block | the start |
| Stag Tooth | room for a third learned skill | skills rest a turn longer | the start |
| Iron Acorn | hits on you are 3 weaker and never move you | goals no longer heal you | the start |
| Honey Jar | sparing pays XP like finishing | the spared return a level higher | the start |
| Silver Thread | once a valley you rise with a third of your HP | falls cost twice the nights | 6 bloods |
| Hunting Horn | two beasts walk with you | you lose your own attack | 12 bloods |
| Moon Dial | 1 more AP every turn | the dark comes 2 turns sooner | 18 bloods |
| Star Mirror | you deal double damage | half your max HP | 24 bloods |

## What stays

**The Grove** keeps every blood you ever spared, freed or took along: 6 bodies, each plain or with one of 5 foreign gifts, 36 in all. One of them can set out with you at level 1. It opens the third boons and four relics. The Grove makes descents more varied, not easier by the numbers. The stones of every winter stand there too.

**Cold nights** open one by one with every dawn you see, and add up: hunters a level higher; a fall costs 5 nights; a night at home heals only half; the dark comes a turn sooner; Elders and the Hart have a third more HP.

## Goals

| Goal | Rule |
| --- | --- |
| **Hunt the Alpha** | Beat the crowned hunter. The first valley is always an Alpha hunt. |
| **Carry the Seed** | Pick up the Sunseed and bring it to the gate. 1 AP less while carrying. |
| **Light the lanterns** | Walk onto all three. Hunters can put each one out once. |
| **Keep the fire** | It must last six turns, or until no hunter stands. Hunters go for the fire or for you, whichever is closer. If it dies you leave without XP or healing. |
| **Break the stones** | Three stones that only a beast's blow can break, yours or theirs. |
| **Outrun the dark** | The night swallows two columns a turn and takes 10 HP from whoever stands in them. Reach the gate. |
| **Free the young one** | Open the cage, then reach the gate. The young one fights beside you; if it lives you can keep it. |
| **The Elder** | Nights 10, 20 and 30. The first one you spared here, or else whoever hurt you most, with two gifts. |
| **The White Hart** | Night 40. It wears the gifts of the two commonest bodies in your pack. The Elders you spared stand with it. Only the Hart waits for a verdict; the others slip away. |

## Scenes

About one valley in three has a scene: one rule, one sentence, one picture. The map shows it on the stop, the fight opens with it, and it stays in the corner. Never the first valley, never the same one twice in four, never more than three plain valleys in a row. A stop has a scene or something you did, not both. Everything a scene will do tonight is on the board before you end the turn.

| Scene | What it does |
| --- | --- |
| **The wind** | Every turn ends with a gust that pushes everybody one hex. It turns by one side at most. |
| **The herd** | Every turn ends with the herd. It takes 5 HP from everybody in the marked row and carries them to its end. There is always somebody in it. |
| **Bad ground** | The outer ring cracks in turn 2 and falls when that turn ends, the next one in turn 4. Ten hexes stay. |
| **The sleeper** | A bear older than the Elders lies in the middle, as solid as a rock. Hit it, or push somebody into it, and when the turn ends it takes 8 HP from everybody within 2 hexes and throws them back 2. |
| **Two packs** | Two more hunters, and two colours. They hunt each other as gladly as you. |
| **The burrow** | A third of the pack is here. One more comes out every turn, unless somebody stands on the hole. |
| **A duel** | You and the leader on an island of 19 hexes, without your beast. It has half its HP and leaves after three turns. |

When you win, one line says what the scene did for you.

## What an Elder does once

At half its HP an Elder rears. You see what will happen and where, and you have one turn. It does it once in its life; stunning it only puts it off, and beating it in time prevents it. The marked hexes move along when you push it.

| Body | |
| --- | --- |
| Fox | calls two young out of the ground. Stand on the mark and one stays in. |
| Shellback | rocks come up around it and hit whoever stands there |
| Moth | whoever it sees within 5 hexes falls asleep; you lose 2 AP. Hide behind a rock, or behind a hunter. |
| Boar | strikes all six ways to the end of the board and throws 2 hexes |
| Toad | water comes up around it |
| Newt | the ring around it burns until morning |
| **The White Hart** | shakes its crown over the whole board. Only the six hexes right beside it are safe. |

Rocks and water never lock you in.

## Heroes

| | HP | Attack (2 AP) | Own skill (1 AP, rests 2) |
| --- | --- | --- | --- |
| **Lal**, archer | 32 | **Shoot**: range 5, 3 damage, pushes 1 | **Tumble**: leap 2 hexes, over anyone |
| **Boran**, warden | 48 | **Hammer**: next hex, 4 damage, pushes 2 | **Heave**: throw a neighbour over your shoulder. It lands open |
| **Saye**, witch | 32 | **Moonfire**: range 4, 3 damage, half to everyone beside the target | **Switch**: trade places with a hunter within 4 |

| Learned | AP / rests | Damage at rank I, II, III | |
| --- | --- | --- | --- |
| **Pounce** | 2 / 2 | 4, 6, 8 | leap over a hunter within 4 and strike it |
| **Charge** | 2 / 2 | 4, 6, 8 | rush a line of 5, push 2 |
| **Quake** | 2 / 3 | 3, 4, 6 | everyone within 2 hexes, and pushes them |
| **Tongue** | 1 / 2 | 2, 3, 5 | drag a hunter within 5 to your side |
| **Dust** | 1 / 3 | 0 | stuns a hunter |
| **Blaze** | 2 / 2 | 3, 4, 6 | sets a line of 3 hexes on fire for 2 turns |

Each hero's very first descent opens with the same scene: two hunters on both sides of you, about to hit you. One step and they hit each other.

## Ground

Each trip goes to one of four lands, whatever the night:

| Land | What is special |
| --- | --- |
| The Hollow | rock, water, brambles |
| The Grotto | springs: they show where they burst tonight, 6 HP and the hunter loses its blow |
| The Frost | ice: whoever is pushed there slides on |
| The Brink | pits: a hunter pushed in is beaten, big ones and you lose 10 HP |

Rock blocks movement and shots. Water blocks walking; whoever is pushed in takes 6, and a hunter loses its blow. Brambles deal 3 to whoever enters. Pushed into something solid: 4, and 4 to the body that was hit. Fire takes 3 from whoever enters or stays. Boards come from fourteen shapes, never the same shape twice in a row, always solvable. Five of them have an outline of their own: a bridge, an island, two halves with a ford, a lake with a shore, a bay. Where the ground ends there is water, or on the Brink a chasm.

## Balance

`cargo run --release -p nights-rules --example meter -- 48 T` plays whole descents with players that want the same and think differently far. The game is in tune when thinking a step further pays and no single habit wins. Reading of 24 December 2026 with an empty Grove, 9 to 72 winters each:

| Player | Lal | Boran | Saye | All | Cold 5 |
| --- | --- | --- | --- | --- | --- |
| Careless: often takes the second best action | 61% | 42% | 60% | 54% | 16% |
| Takes the best single action, again and again | 79% | 81% | 86% | 82% | 43% |
| Plans the whole turn | 100% | 100% | 100% | 100% | 78% |

The second player, 64 winters each: 81% when it mixes, 62% when it spares everyone, 38% when it finishes everyone.

These are programs, not people. Read them as a ranking. The third one plans whole turns with the exact forecast and never tires, which nobody does.

## Changed from 11.0

The choice between two roads is now the trip map. Rest on the road is the fire. The Tinker is no longer a tale but a stop. A region no longer belongs to ten nights. 11.0 stays in `kontrol/surum-11.0`.

## Look

One hand: the cover painting. Every land is one painted plate with its own rocks, brambles, water and a front layer that lies over the lower edge. A light falls from where the sun or moon stands in the plate, and lamps, fires and lanterns light whoever is near. The light fades turn by turn, so you see the dark coming.

Characters are painted cut-outs with a dark outline. Ten to twelve painted poses carry the big moments. A skeleton bends the paint between them, so legs walk, tails and ears trail, heads follow whoever moves and chests breathe. Two rules keep it crisp: there is never a crossfade between two paintings, only a cut halfway, and paint bends only so far; what has a longer way to go jumps at the cut. Whoever lies down is a heap that sinks and does not bend. Eyes do not blink: that needs the place of the eye in more than five hundred paintings.

A new sheet needs its bones: `python3 tools/rig.py fit <sheet>`, a look with `rig.py look`, corrections in `tools/joints.py`, then `rig.py build` writes `assets/rig/figures.bin`. A sheet without bones is a stiff card. `NIGHTS_FILM="9; fox-2 walk; fox-2 fight" ./dipkok` lays the moments side by side, `NIGHTS_SLOW=0.2` plays the game in slow motion.

Fixed camera, whole board in view, 9 × 6 large hexes.

**Colour ownership:** gold = something you can do; coral red = something that will hurt you; bone white = family and evolution; teal = your own reach. Nothing else uses them at full strength.

**HUD:** goal and turns on top, hero, skills and beast below, End turn with the forecast on the right. Details live in one card that opens on hover. No sentence longer than ten words on the board.

## Sound

Real recordings, layered: ground under your feet, wood, stone, fire, water, ice. What you hear tells you something you can use.

- **Voices.** Every body has a voice of its own, for hurt, for calling and for being content. Age and the beast itself set how high it is, so you know yours by ear. Kin cry out when one of theirs falls. A beast you click in the Den answers.
- **Danger.** In a fight the music has a calm part and a hot part. The hot one comes in below 45 % health, with a dying fire or with the dark, and leaves above 60 %. If ending the turn now would kill you, the music steps back and you hear your heart. It stops when you have found a way out.
- **Places.** Each land has its air, its steps and its two pieces of music. Elders and the Hart have their own. Fire on the board crackles, and the dark howls once the night is over. The village has three pieces that take turns with a pause between them, and a trip has two.
- **Moments.** A music box for a birth, a horn for a goal, a violin for a fall. The music makes room for them.
- **Levels.** Music files at -18 LUFS, air at -24 to -28, blows on top. A crowd of blows is as loud as one great blow, not louder. All audio together stays under 60 MB, and a test keeps it there.

`docs/CREDITS.md` names the source, author, licence and address of every file. A sound is one cue: `name.wav`, more takes as `name-2.wav`, one land's own as `name-frost.wav`. `src/sound.rs` finds them by name.
