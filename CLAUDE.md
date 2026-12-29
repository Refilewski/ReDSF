# ReDSF: a new engine for Driver: San Francisco, and tools for the original game

Answer the user in Polish. **Everything written in the repository is in English** (user's decision, 2026-12-27).
The user has a limited quota: read only the files the request is about.

Everything is in `rebase/` (formerly remaster): the engine that reads the game's files, and the tools and MCP servers that start, drive and measure the original game. Start with `rebase/CLAUDE.md`, then `docs/engine.md`.
**All documents lie in `docs/`** (the user, 2026-12-28), one for each folder of `rebase/` (`engine.md`, `code.md`, `compare.md` and so on), decisions and findings in `docs/decisions.md`. New ones go there too. Only what has to stand elsewhere does: `CLAUDE.md`, the skills, the main `README.md`, `rebase/LICENSE.md` and other people's documents in `rebase/lib`.
**The graphics mod for the original game is gone from here** (the user, 2026-12-28): the last version is the tag `mod-final`, the folder with everything lies at `../ReDSF-mod`. It is not developed any more; do not touch it without being asked.

**First command of a session: `python tools/dev.py`** (half a second: git, what is running, mods on or off, stale builds, last tests, next step).

| Command | When |
|---|---|
| `python tools/dev.py check` | after renaming something or changing documents, and before a commit: links, names of files, syntax, Polish leftovers, game data in git |
| `python tools/dev.py space` | what takes room and what of it can be made again |
| `python rebase/test.py --changed` | after a change in rebase: only the groups whose files changed |
| `python rebase/compare/shots.py` | after a change in the engine's picture: 17 pictures against the saved ones |
| `python tools/redsf_bot.py` | after a push with new findings about the original game: shows what the ReDSF bot would put on Discord; `--send` sends it (rule 9) |

**What to do next: `docs/TODO.md`.** Shared: `Driver San Francisco/` (the game), `.mcp.json`, `tools/dev.py`.
Repository: https://github.com/Refilewski/ReDSF (public since 2026-12-27: whatever is pushed, everybody sees), branch `main`. The game, copies, recordings and build results are only on the disk (`.gitignore`).
The hidden `opennr-test` is a link to `../ReDSF-mod/opennr-test`: older `undo.ps1` scripts in `_backup` of the game need it. Do not delete it.

## Rules

1. Nothing here depends on the mod. Copies of other people's parsers are in `rebase/lib`.
2. Delete nothing in the game's folder and change nothing: it is only read. The one exception are copies of the saves in `_backup`.
3. Before every start of the game copy the saves (`Documents\Ubisoft\Driver San Francisco`). An autosave was lost once.
4. The game and the keyboard belong to the user. Claude only starts and closes the game and reads logs.
5. Downloads, commits, pushes and registry changes only with the user's consent.
6. Move unneeded files to the Recycle Bin, do not delete them for good. Keep temporary files outside the project.
7. **The plan is `docs/TODO.md`** (the user, 2026-12-28): everything still to be done stands there and nowhere else, first what the original game has and ours has not; new wishes go there at once. **What is done from the real game stands in `docs/DONE.md`**, with how it is known (measured, read in the program, from the files, ours); a finished point moves there.
8. **After every finished task** (the user, 2026-12-28) update `docs/TODO.md` and `docs/DONE.md` first, then write everything needed to resume (state, findings, the user's decisions, the next step) into the project's text documents and into memory, without being asked. Then **always end the answer by reminding the user of `/clear`**: say that the state is saved and that `/clear` is safe now, or what is still missing.
9. **Findings go to Discord in batches** (the user, 2026-12-28): what was read out of the original game (features, formats, addresses, names) is written into the documents first, as always. After the push at the end of a task run `python tools/redsf_bot.py`, look at the list, then `--send`; no need to ask for each batch. One batch a task, not one message a finding. A new chapter goes into `SOURCES` of the script. No game files, no decompiled code, no names of private people. How: `docs/discord.md`, "The bot".
   And one message about the task itself in `#whats-new-ai` (the user, 2026-12-29): `docs/discord.md`, "The AI's channel".
10. **The user does not judge whether something is right or wrong; Claude does, with a test** (the user, 2026-12-28). For everything that the original game has (cameras, driving, Shift, traffic, interface, sound) write a test that does the same thing in the original game and in our engine, compare them by numbers and decide from the difference whether it is 1:1. Do not ask the user for a verdict and do not leave such a thing as "not judged": it is "measured, so far apart" or "not measured yet". The tests: `docs/compare.md`.
11. **Files made from the game's files never go into the repository or a package** (the user, 2026-12-28): also not enlarged, sharpened or repainted ones (textures, badges, icons, sounds), and not when somebody sends them. Instead write a script or a step of the program that makes them on the player's computer from the player's own copy of the game, at the installation or the first start: enlarge, scale, convert. The program works without them too. First case: the sharper makers' badges (`badges.png`, read by `Menu::badges`), for which naymapl writes the script.

How to work (resuming, testing in the game, finishing): the skill `driver-sf`.
