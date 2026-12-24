# 13.0: where it stands (24 Dec 2026, 07:10). The user stopped here: "continue later".

Job: the user's "hepsini düzelt, ultracode" about five faults (first ten minutes, living village, beasts as characters, fights alike, motion and sound). Design and working rules: `plan.md`.

**Installed game: still 12.0** (`target/release/dipkok`, backup `kontrol/surum-12.0`). The project's own `src/ rules/` are 12.0 plus the version bump to 13 (save migration from nights-12); everything else of 13 is only in this folder.

Done
1. Round 1: five parts built, four reviewed (`raporlar-tur1.json`, findings per area in `bulgular/`).
2. Merged in `base` (scratch git, branch `main`, c8ef67a). 145 tests green (129 rules, 16 game). Bots, 24 runs x 3 heroes: H 44, G 76, spare-all 51, finish-all 25; T 100 (9 winters only).
3. The user opened this state from `deneme/` (own save folder in `deneme/data`), about 07:04. No opinion on it yet: ask.

Stopped in the middle
- Round 2, fixes for the findings. Unfinished and untested work is committed on the branches fights 4585cba, beasts 2378596, village b2bc966, motion d6cf77e (`labs/<name>`); sound had changed nothing. Motion also has about 22 new or changed files under `labs/motion/assets` (not in git).
- The workflow was stopped before anybody reported, so nothing says which findings are done: read each diff against `bulgular/<lab>.json`.
- Script of round 2 (five fixers with their briefs): ~/.claude/projects/-home-aytzey-Documents-Dipkok/734b55df-bc61-44d6-ba12-030cc60db72f/workflows/scripts/forty-nights-13-fixes-wf_444fe55d-ec9.js. When starting it again, tell each fixer to go on from the last commit of its branch.

Then
4. Merge again (fights, beasts, village, motion, sound). Assets: `OLD=<this folder>/assets-tur1 kontrol/araclar/topla.sh <lab>...`. The 8 old sounds (adim, born, hasar, level, uc .wav; cark, dip, kalp .ogg) still lie in four labs and must not come back.
5. Fresh reviewers on the whole game: first fifteen minutes, one whole winter, a second winter. Then balance (cold 0 and 5, JUDGE 0/1/2), random input, frame times on a quiet computer (goal p99 under 17 ms, never shown so far).
6. Copy to the project tree, update docs/DESIGN.md, README, docs/CREDITS.md (must ship, the music is CC BY 4.0), tools that still say nights-12 or stage12; release, open with `kontrol/araclar/open.sh`.

Watch out
- Tools: `kontrol/araclar/lab.sh` (head explains it; `main` = base). Build cache, dumped saves and the reviewers' evidence are in /tmp/claude-1000/dipkok-work and vanish with a reboot; the first build then takes several minutes. `shots` there is a link to `shots/` here and has to be made again.
- Nobody has listened to any sound.
- / is nearly full (3 GB). /tmp/claude-1000/dipkok-work/labs/motion/review holds 2.1 GB of recordings that a reviewer was not allowed to delete: the user decides.
