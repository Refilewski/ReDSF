# ReDSF: a new engine for Driver: San Francisco, and tools for the original game

These are the rules for every AI that works here (Claude Code, Codex, ChatGPT, local models), and the only place where they stand. **Before work in `rebase/` read `rebase/CLAUDE.md` too**, whichever AI you are.

## What this is

- ReDSF is a fan-made engine (Rust, Vulkan 1.3, GLSL) that reads the files of the player's own PC 1.04 copy of Driver: San Francisco, plus tools that run and measure the original beside it.
- Original must match the 2011 game in picture and driving, proven by measurement. Console is the picture of the console versions. Modern is meant to differ (ray tracing, weather, night).
- There are no missions or story in the engine yet. The plan and its order: `docs/TODO.md`.
- Cars of other games come from uni-ReDSF (`../uni-ReDSF`), a separate MIT repository. The engine itself is not open source: `rebase/LICENSE.md`.

## Most important

1. The repository is public. Never commit game files, anything made from them, decompiled code or Ubisoft's scripts.
2. The game's folder is read only. Copy the saves before every start of the game.
3. Look up how the original does something, do not guess. "1:1" needs a test with numbers.
4. No GPL code. Check the licence and write down the source before using anyone's code.
5. Commits, pushes and downloads only with the user's consent.
6. Say what was not tested. Without the game or the user's PC, write "not measured yet".

"Rule 10" and the like in the documents mean the numbers under "Rules" below, not these.

## The project

Answer the user in Polish. **Everything written in the repository is in English** (user's decision, 2026-12-27).
The user has a limited quota: read only the files the request is about.

Everything is in `rebase/` (formerly remaster): the engine that reads the game's files, and the tools and MCP servers that start, drive and measure the original game. Start with `rebase/CLAUDE.md`, then `docs/engine.md`.
**All documents lie in `docs/`** (the user, 2026-12-28), one for each folder of `rebase/` (`engine.md`, `code.md`, `compare.md` and so on), decisions and findings in `docs/decisions.md`. New ones go there too. Only what has to stand elsewhere does: `AGENTS.md`, `CLAUDE.md`, the skills, the main `README.md`, `rebase/LICENSE.md` and other people's documents in `rebase/lib`.
**The graphics mod for the original game is gone from here** (the user, 2026-12-28): the last version is the tag `mod-final`, the folder with everything lies at `../ReDSF-mod`. It is not developed any more; do not touch it without being asked.

**First command of a session: `python tools/dev.py`** (half a second: git, what is running, mods on or off, stale builds, last tests, next step).

| Command | When |
|---|---|
| `python tools/dev.py check` | after renaming something or changing documents, and before a commit: links, names of files, syntax, Polish leftovers, game data in git |
| `python tools/dev.py space` | what takes room and what of it can be made again |
| `python rebase/test.py --changed` | after a change in rebase: only the groups whose files changed |
| `python rebase/try.py [word]` | after a change in how the game plays (Shift, horn, police, changing cars): scripts played by the real code **without a graphics card, a window or sound**, in seconds. First choice before starting ReDSF or the game; a new behaviour gets a script in `rebase/compare/plays` |
| `python rebase/compare/both.py [name]` | what the original does, and whether ours does the same: one script played in both, the differences printed (`docs/compare.md`, "One script in both"). `--again`: without the game. First choice for a question about the original's behaviour |
| `python rebase/compare/shots.py` | after a change in the engine's picture: 17 pictures against the saved ones |
| `python tools/redsf_bot.py` | after a push with new findings about the original game: shows what the ReDSF bot would put on Discord; `--send` sends it (rule 9) |

**What to do next: `docs/TODO.md`.** Shared: `Driver San Francisco/` (the game), `.mcp.json`, `tools/dev.py`.
Repository: https://github.com/Refilewski/ReDSF (public since 2026-12-27: whatever is pushed, everybody sees), branch `main`. The game, copies, recordings and build results are only on the disk (`.gitignore`).
The hidden `opennr-test` is a link to `../ReDSF-mod/opennr-test`: older `undo.ps1` scripts in `_backup` of the game need it. Do not delete it.

## Rules

1. Nothing here depends on the mod. Copies of other people's parsers are in `rebase/lib`.
2. Delete nothing in the game's folder and change nothing: it is only read. The one exception are copies of the saves in `_backup`.
3. Before every start of the game copy the saves (`Documents\Ubisoft\Driver San Francisco`). An autosave was lost once. **Tests run with the sound of the application muted in the system** (the user, 2026-12-29), the game and ReDSF alike: only that program's own slider in the volume mixer of Windows, given back at the end (`rebase/common/mute.py`). Nothing for it goes into the engine's code or the player's settings. `game.start` does it for the game; a script that opens ReDSF calls `mute.mine()` first; when starting ReDSF by hand for a test, run `python rebase/common/mute.py ReDSF.exe` beside it. With sound only when the test is about sound: `DSF_SOUND=1`. **Never run ReDSF after a build without checking that the build was good** (2026-12-29: an old program did not know a new switch and opened the game with sound).
4. **The AI may start the original game by itself whenever it needs it, without asking** (the user, 2026-12-29), and should: a measurement in the running game comes before reading the code alone. Rule 3 stays (copy of the saves, sound muted), look first whether the user plays already, and close what you started. It drives and switches things through our tools (`dsf-pair`, `dsf-code`); the keyboard and the mouse stay the user's.
5. Downloads, commits, pushes and registry changes only with the user's consent.
6. Move unneeded files to the Recycle Bin, do not delete them for good. Keep temporary files outside the project.
7. **The plan is `docs/TODO.md`** (the user, 2026-12-28): everything still to be done stands there and nowhere else, first what the original game has and ours has not; new wishes go there at once. **What is done from the real game stands in `docs/DONE.md`**, with how it is known (measured, read in the program, from the files, ours); a finished point moves there.
8. **After every finished task** (the user, 2026-12-28) update `docs/TODO.md` and `docs/DONE.md` first, then write everything needed to resume (state, findings, the user's decisions, the next step) into the project's text documents, and into memory where the AI has one, without being asked. Then **always end the answer by reminding the user to begin anew**: `/clear` in Claude Code, `/new` in Codex, a new chat in ChatGPT. Say that the state is saved and that this is safe now, or what is still missing.
9. **Findings go to Discord in batches** (the user, 2026-12-28): what was read out of the original game (features, formats, addresses, names) is written into the documents first, as always. After the push at the end of a task run `python tools/redsf_bot.py`, look at the list, then `--send`; no need to ask for each batch. One batch a task, not one message a finding. A new chapter goes into `SOURCES` of the script. No game files, no decompiled code, no names of private people. How: `docs/discord.md`, "The bot".
   And one message about the task itself in `#whats-new-ai` (the user, 2026-12-29): `docs/discord.md`, "The AI's channel".
10. **The user does not judge whether something is right or wrong; the AI does, with a test** (the user, 2026-12-28). For everything that the original game has (cameras, driving, Shift, traffic, interface, sound) write a test that does the same thing in the original game and in our engine, compare them by numbers and decide from the difference whether it is 1:1. Do not ask the user for a verdict and do not leave such a thing as "not judged": it is "measured, so far apart" or "not measured yet". The tests: `docs/compare.md`.
11. **Files made from the game's files never go into the repository or a package** (the user, 2026-12-28): also not enlarged, sharpened or repainted ones (textures, badges, icons, sounds), and not when somebody sends them. Instead write a script or a step of the program that makes them on the player's computer from the player's own copy of the game, at the installation or the first start: enlarge, scale, convert. The program works without them too. First case: the sharper makers' badges (`badges.png`, read by `Menu::badges`), for which naymapl writes the script.
12. **Either DaVinci Resolve or the ReDSF engine, never both at once** (the user, 2026-12-29): the memory of the graphics card is not enough. Record first and end the engine, then start Resolve; save and close Resolve before the engine starts again, also for a single picture (`--shot`, `--still`) or a test that draws. Look with `tasklist` first.
13. **What is not 1:1 with the game but was made and is good goes to "Beyond the original"** (the user, 2026-12-30): whoever made it (a pull request, a player, an AI), it is not thrown away and not mixed into the original's behaviour. It becomes a switch of its own on that page of the menu (`rebase/engine/src/beyond.rs`, Mods), **off by default**, with a tip that says what the original does instead, its author named, a test for on and off, and a line in `docs/WORLD.md`, "Beyond the original". With all switches off ReDSF stays the game's. What is broken or breaks another rule here (licence, game files) does not get in.

How to work (resuming, testing in the game, finishing): the skill `driver-sf`. **An AI without skills reads `.claude/skills/driver-sf/SKILL.md` as an ordinary document.**

## Working within limits

- Correct comes first: a wrong fix done twice costs more than a careful one.
- One task per session. For an unrelated task suggest a new chat.
- Search first, then read only the matching lines. No whole files over about 400 lines unless needed, no re-reading of unchanged files, no scan of the whole repository.
- Never load into context: build output, binaries, game data, full decompiler dumps, `rebase/lib/driversf-forza/research` as a whole. Query them with a script and print only the answer.
- Limit command output. **Do not run all tests, only those the change needs** (the user, 2026-12-29, said twice): the AI chooses which tests the change needs, `test.py --changed` or single ones; all of them only when it thinks so itself. Say which were run and which not.
- **Known errors are not checked again** (the user, 2026-12-29): a test that is known to fail and stands in `docs/TODO.md` (now none; `rust shift` passes since 2026-12-30) is not run or looked into anew, unless the change touches that very part. Name it as known in the answer and go on.
- More than about 10 similar items: write a script.
- Small edits. No unrequested refactors. Do not paste code that is already saved in a file.
- Two failed attempts at the same fix: stop, write down what they showed, change the approach or ask.
- Subagents only when the user asks.
- Do not guess the remaining limit. Split large jobs into stages that are useful alone, most important first, and save the state in `docs/TODO.md` after each.
- Suggest a model that fits: small or local for renames and bulk naming, mid-tier for normal features, the strongest for hard reverse engineering and engine bugs. Names from small models are guesses until checked (2026-12-27: one in five was wrong).
