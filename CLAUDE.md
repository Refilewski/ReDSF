# ReDSF: a monorepo for Driver: San Francisco, two separate projects

Answer the user in Polish. **Everything written in the repository is in English** (user's decision, 2026-12-27).
The user has a limited quota: read only the files of the project the request is about.

| Project | Folder | Start with |
|---|---|---|
| **Mod**: a nicer original game on a Radeon (FSR, NR, AO/GI/SSR, menu) | `mod/` | `mod/CLAUDE.md`, then `mod/STATUS.md` |
| **Rebase** (formerly remaster): a new engine that reads the game's files | `rebase/` | `rebase/CLAUDE.md`, then `rebase/engine/README.md` |

**First command of a session: `python tools/dev.py`** (half a second: git, what is running, mods on or off, stale builds, last tests, next step).

| Command | When |
|---|---|
| `python tools/dev.py check` | after renaming something or changing documents, and before a commit: links, names of files, syntax, Polish leftovers, game data in git |
| `python tools/dev.py space` | what takes room and what of it can be made again |
| `python rebase/test.py --changed` | after a change in rebase: only the groups whose files changed |
| `python rebase/compare/shots.py` | after a change in the engine's picture: 17 pictures against the saved ones |
| `python tools/redsf_bot.py` | after a push with new findings about the original game: shows what the ReDSF bot would put on Discord; `--send` sends it (rule 9) |
| `mod/tools/build-mod.ps1` | after a change in the mod: builds and runs its 13 tests |

**What to do next: `TODO.md`.** Shared: `Driver San Francisco/` (the game), `START-GAME.bat` (starts the game with a choice of NR strength), `.mcp.json`, `tools/dev.py`.
Repository: https://github.com/Refilewski/ReDSF (public since 2026-12-27: whatever is pushed, everybody sees), branch `main`. The game, `opennr-test`, copies, recordings and build results are only on the disk (`.gitignore`).
The hidden `opennr-test` is a link to `mod/opennr-test`: older `undo.ps1` scripts in `_backup` need it. Do not delete it.

## Rules for both

1. The projects are separate: do not make one depend on the other. Rebase has its own copies of parsers in `rebase/lib`.
2. Delete nothing in the game's folder. Rebase only reads it. The mod changes files after a copy to `_backup/<label>-<date>/` with an `undo.ps1`.
3. Before every start of the game copy the saves (`Documents\Ubisoft\Driver San Francisco`). An autosave was lost once.
4. The game and the keyboard belong to the user. Claude only starts and closes the game and reads logs.
5. Downloads, commits, pushes and registry changes only with the user's consent.
6. Move unneeded files to the Recycle Bin, do not delete them for good. Keep temporary files outside the project.
7. **The plan is `TODO.md`** (the user, 2026-12-28): everything still to be done stands there, in waves, and nowhere else; new wishes go there at once.
8. **After every finished task** (the user, 2026-12-28) update `TODO.md` first, then write everything needed to resume (state, findings, the user's decisions, the next step) into the project's text documents and into memory, without being asked. Then **always end the answer by reminding the user of `/clear`**: say that the state is saved and that `/clear` is safe now, or what is still missing.
9. **Findings go to Discord in batches** (the user, 2026-12-28): what was read out of the original game (features, formats, addresses, names) is written into the documents first, as always. After the push at the end of a task run `python tools/redsf_bot.py`, look at the list, then `--send`; no need to ask for each batch. One batch a task, not one message a finding. A new chapter goes into `SOURCES` of the script. No game files, no decompiled code, no names of private people. How: `docs/discord.md`, "The bot".
10. **The user does not judge whether something is right or wrong; Claude does, with a test** (the user, 2026-12-28). For everything that the original game has (cameras, driving, Shift, traffic, interface, sound) write a test that does the same thing in the original game and in our engine, compare them by numbers and decide from the difference whether it is 1:1. Do not ask the user for a verdict and do not leave such a thing as "not judged": it is "measured, so far apart" or "not measured yet". The tests: `rebase/compare/README.md`.

How to work (resuming, testing in the game, finishing): the skill `driver-sf`.
