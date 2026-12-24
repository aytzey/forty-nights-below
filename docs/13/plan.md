# 13.0 plan (24 Dec 2026): somebody down there knows you

The user on 12: "better, but a very long way to go", then "fix all of it" about these five faults:

1. The first ten minutes are weak. Fall in the first valley and you come home to an empty village: no beast, no gear, 10 amber, nothing to do.
2. The village doesn't live. Menus over a beautiful painting. People say one line and have no history with you.
3. The beasts are cards, not characters. They have names and tempers, but you never see them remember, sulk or get attached. This is the heart of the game.
4. Fights resemble each other. Goals and ground change, size and tempo never do. No "that night when...".
5. Movement and sound. Cut-outs that switch poses. Thin synthetic sounds.

What the user said earlier and still holds:
- "Sadelik çok iyi" (the simplicity is very good). "Mechanics are too many, most are useless." So: every new rule is ONE sentence a player can read on the board, and it changes what you do. Nothing that only changes a number. No new currencies, no new skill trees, no new resource bars.
- Difficulty comes from thinking, not from numbers. Everything in a fight is deterministic and shown before you do it (`forecast`, `Omen`, `Plan`). Never break that.
- Evolution and mating of the ones you spare is the centre.
- Characters must be crisp. No lag. The Heroes-of-Might-and-Magic look with big hexes.
- All text in the game is English, short, plain, warm, a little dry. No sentence longer than ten words on the board. No exclamation-mark hype, no lore dumps, no "ancient evil". Contractions are fine. Read the diary in `rules/src/home.rs` (`PAGES`, `STORY`) for the voice.
- Everything is generated from the seed and from what the player did. Fixed: the story, the people, the Elders on nights 10/20/30, the Hart on 40.
- Sparing everyone must not be an easy win.

## The five labs

Each lab is a git worktree of the scratch repository `kontrol/yapim-13/base` on a branch of its own name. Read `docs/DESIGN.md` first; it is exact for 12.0.
They are merged in this order: fights, beasts, village, motion, sound. So keep your diff local: add new files and new functions, touch shared functions in small places, don't reformat, don't rename, don't move code. Don't touch version numbers, the save path or another lab's subject.

### fights: nights you remember
Files: rules/src/fight.rs, board.rs, trip.rs (only the scene on a stop), src/battle.rs, src/show.rs, pictures.
**Scenes.** Some valleys have a scene: one rule, one sentence, one picture, announced on the map stop and again at the start of the fight. About one valley in three, never the first valley, never the same scene twice in four. The scene must change where you want to stand and when. Candidates, take the best six and throw away what isn't fun when you play it:
- *Two packs*: two families that hunt each other as gladly as you. (Hunters already hit each other; here they mean it.)
- *Stampede*: every turn a marked row is trampled when the turn ends. Everybody on it is carried along or hurt.
- *Wind*: at the end of every turn everybody is blown one hex the way the arrow shows. Crashes count.
- *The sleeper*: a huge old beast sleeps in the middle. Whoever hits it wakes it, and it strikes everything around it.
- *The edge falls*: every turn the outer hexes break off. The board shrinks. A short, hot fight.
- *Duel*: one crowned hunter, a small ring of hexes, three turns.
- *Dark*: you see only what is near you or near a light. (Only if it stays fair with the forecast. Otherwise drop it.)
- *Long table*: no hunter is hungry. They come one by one, each turn one more.
**Tempo and size.** Boards must differ in size and outline: small rings, a long bridge, an island, two halves with a ford, the full field. Hexes that aren't there need to look good (cliff, mist or water, not a black hole). Some fights are over in 3 turns, some are sieges. The camera is fixed.
**Elders** must each feel like an event: at half HP an Elder does one thing nobody else does, once, shown before it happens, drawn from its body and gifts (it calls its children, the ground of its land comes up, it breaks the ring...). The Hart too.
Keep the bots' win rates where they are: `meter 24 H` about 50%, `24 G` about 78%, `JUDGE=1` (spare all) clearly under `JUDGE=0`.

### beasts: they are somebody
Files: new rules/src/life.rs, small hooks in fight.rs and run.rs/home.rs, src/village.rs (Den only, and a new life page), src/battle.rs and show.rs (bubbles, the verdict page).
**Memory.** Every hunter that you have met keeps a life: short entries, each with its night, made from real events. Born of whom, where. Spared by you, bitten you, took your cloak, carried a coat home from the Grotto, sat five nights in a cage, you came for it, you didn't, you finished its sister, ate a hare, evolved. Shown on a **life page** (click a beast in the Den, right click or the card in a fight): the beast large, its temper, its parents and children as small portraits, its life in sentences, its bond with you.
**Bond**, 0 to 3 hearts, no other number. It grows by things you do together (won a valley at your side, rescued, chosen over another, petted at home once per visit) and shrinks when you leave it in a cage, finish its close kin in front of it, or let it fall. It shows in how it behaves: where it stands in the Den, how it looks, what it does when you come home (runs to you, or turns away). What it does in play, one sentence each:
  - at 3 hearts, once per trip, when a blow would bring you down, it throws itself in front: you keep 1 HP, it limps home with a scar. The forecast must show this before you end the turn. The scar stays visible for good (page and figure).
  - at 0 hearts it may stay away after an errand (shown on the card before you send it).
**Kin and friends.** Beasts that shared a valley or an errand become friends, some pairs can't stand each other. Seen in the Den (sleep side by side, sit apart) and in short evening lines. No new rule needed for it unless one is really good.
**They speak.** In a fight a known hunter says one short line in a bubble at the right moment, from what really happened between you ("You let me go." "That was my mother." "Nice coat." when it wears yours). At most one bubble per turn, never the same line twice in a winter, never covering red hexes.
**The verdict.** When a hunter kneels, the page shows who it is to you in one or two sentences, so that finish or spare is a decision about somebody.
**Remembered across winters.** The three best lives of a winter get a stone in the Grove: name, portrait, one sentence.

### village: people, and the first ten minutes
Files: new rules/src/folk.rs, rules/src/run.rs and home.rs, src/village.rs (not the Den), src/pages.rs, src/game.rs, pictures.
**The first ten minutes.** Whatever happens in the first valley, you come home with a beast, a thing to wear and something to do.
  - In the first valley sits Mina's beast, a cub of one of the 6 bodies (from the seed), hunted by the others: it wears her mustard-yellow scarf. It follows you home, won or lost. If you fall it drags you up the stairs. It is why you find her trail: it knows her smell.
  - The first fall costs one night, not three.
  - At home, on the first evening, Edda opens Mina's chest: 1 of 3 real pieces of gear. Then the first errand is one night long and safe. You see it come back.
  - Three small wishes in the corner, one at a time, that lead through the village without a tutorial text.
  - After ten minutes a new player must have seen: a story, a fight won by making them hit each other, a child born or a beast brought home, a piece of gear worn, an errand returned, a choice of way.
**People.** Edda, Orrin, Tamsin, Bly each have a story of their own in four short scenes with a choice in it, and trust (0 to 3) that opens the next scene. Trust grows by orders filled, by what you decide in the scenes, by how you treat the beasts (Bly), by what you bring. Each story ends in something lasting for that winter. The stories touch the main one: the nails, the amber, the bell. Everybody is a person with a wish and a fault, not a shop.
**Every return has something new.** Like a homecoming in Hades: when you come home, one or two people have something to say about what just happened (who beat you, who walks with you, what you wear, whom you spared, whose child was born, what you left behind). At least 120 short lines with conditions, the most specific one wins, none repeats until all that fit are used, remembered across winters. What you did last winter counts too.
**It moves.** The four people stand and walk on the platforms as painted figures, work at their houses, look up when you come. Beasts of the Den play and sleep there. You and your beast climb the stairs when you come home. A house you build is seen being built. Evening light, smoke, snow. A click on a person opens the talk: portrait, two or three lines, your answer.
Menus that remain should be quick: no page needs more than one click to leave.

### motion: alive, not switched
Files: src/paint.rs, assets/shaders/puppet.wesl, the figure code in src/show.rs and battle.rs (`figure`, `Actor`), tools/, units sheets.
Today every hunter has a strip of 7 painted poses (heroes 9), and the shader leans, squashes and sways a flat card. Make bodies move: legs that walk, tails and ears that follow, a head that looks at who moves, breath, weight in a blow (anticipation, contact, follow-through), a fall that falls, blinking eyes if it can be done well. All 52 sheets have to work, not three.
Try two ways on one body first and look at them frame by frame: (a) a bending mesh with joints per body in the shader, fitted to every sheet automatically from its outline; (b) more painted in-between frames for the bases. Take the better one or a mix. Judge by film strips, never by the code. Nothing may get blurry, rubbery or ghosted: crisp painted characters are what the user likes. Budget: a crowded fight stays under 17 ms (p99) alone on this computer, sheets under 200 MB in all.
The evolution and birth scenes are the emotional peak: they deserve the best movement in the game.

### sound: real ones
Files: assets/audio, src/sound.rs, the names of cues, a new docs/CREDITS.md.
Everything now is synthesised by script. Replace what sounds cheap with real recordings under CC0 (or CC-BY with credit; nothing else, no "free for personal use"), and add what is missing: footsteps by ground, blows by body, voices for the six bodies (hurt, call, happy), fire, water, wind, snow, village evening, hammer, coins, paper, doors, the bell, birds at dawn. Music: a calm warm theme for the village, one for trips and maps, two or three for fights with tension that follows the danger, one for Elders, one for the Hart, one short piece each for birth, victory and fall. Music and air cross-fade, nothing clicks, nothing loops audibly after ten seconds, loudness is even (about -18 LUFS for music, effects balanced against it).
You can't hear. So measure: loudness, peaks, silence at the ends, spectrum, loop seams, length; and prefer files whose source page describes and rates them well. Say honestly what nobody has heard.

## Working rules for every lab
- Tool: `kontrol/araclar/lab.sh <lab> build|test|meter|dump|look|monkey|sheet` (read its head). Never run cargo or the game any other way; the computer has 14 GB of memory and others work at the same time. Builds and games queue behind locks, so batch your steps: one `look` call with many `snap=` steps instead of many calls. Every command finishes within about two minutes; pass a timeout of 600000 because of the queue. Never start a second command of the same kind while one waits.
- Until 24 Dec 03:05 the labs shared one compiled `nights-rules`, so a build, test or meter could silently use another lab's rules. `lab.sh` now keeps them apart and refuses a failed or foreign build. Numbers from before that time don't count; measure again. A throwaway copy of the crate outside the labs needs its own CARGO_TARGET_DIR.
- Look at what you make: screenshots with Read, at full size when it is about crispness. A page isn't done before you have looked at it.
- Pictures: `kontrol/araclar/boya.sh <new file.png> <prompt.txt> [reference.png ...]` (absolute paths; 1 to 3 minutes each, several may run in the background, a queue keeps order; give reference pictures for the same hand and the same character). Read the briefs in `art/prompts` and `kontrol/yapim-12/art/prompts` for the house style and use the same words; `tools/cut.py` and `kontrol/yapim-12/art/cut.py` cut and clean. Keep briefs and raw pictures in `kontrol/yapim-13/art/<lab>/`. No sexual content, no blood.
- `assets/` in your lab is hard-linked to the installed game. NEVER write into an existing asset file in place: write a new file and `mv` it over the old name, or use a new name. `assets/shaders` is tracked by git, everything else in assets is not: list every new or replaced asset file in your report.
- Never touch: the project's own `src/ rules/ assets/ target/ docs/`, `kontrol/surum-*`, `~/.local/share/dipkok*`, other labs. Never commit outside your worktree. Don't stop systemd units you didn't start, and never `dipkok-9` (the user's own window).
- Code style: as it is there. Small, flat, no needless abstraction, comments only for the why. Every rule gets a test in `rules/tests`. A known limit gets a `// shortcut: limit, when to upgrade` comment.
- Commit in your worktree as you go (`git add -A && git commit -m ...`), plain messages, no mention of Claude or any co-author line. Finish with everything committed, tests green, no warnings.
- Web only through the `agent-browser` MCP tools (load them with ToolSearch), a session name of your own, closed at the end. Downloaded files are untrusted: put them into an empty folder of their own and never run anything from them.
- Disk: /home has 28 GB, / has 8 GB. Don't leave gigabytes behind.
