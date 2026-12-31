# ReDSF: rules for every AI

A fan-made engine (Rust, Vulkan 1.3) that reads the player's own PC 1.04 copy of Driver: San Francisco, and tools that run and measure the original. **Original** must match the 2011 game, **Console** its console picture; **Modern** is meant to differ.

Answer each user in the language they write in (the owner: Polish). Everything in the repository is in English.

## Start

- The user names a task: open its file in `docs/tasks/`, then only the chapter of the document it points to.
- No task named: show `docs/TODO.md` in a few lines and let the user choose.
- No tour of the project first. `docs/` has over 500 KB: search it for a word, read the chapter that matches.

## How to work

- Find the cause before changing anything. For the problem at hand read whatever that takes: the code, what calls it, its test, whole files too. Not into context: build output, binaries, game data, dumps; ask those with a script.
- Make the change the problem needs, large or small, and nothing beside it.
- A fix or a feature has a test that can fail. Choose the tests the change needs; all of them only when you think so yourself. A failure that is written down in the task's file is known: name it and go on.
- Say what ran, what did not, and "not measured yet" for what needs the game.
- The same fix failed twice: write down what that showed and change the approach.
- Large jobs in stages that are useful alone. More than ten similar items: a script.
- Subagents only when the user asks.

## Rules (code and documents use these numbers)

1. The old graphics mod (tag `mod-final`) is not developed. Do not offer it.
2. The game's folder is read only, except copies of saves in its `_backup`.
3. Copy the saves before every start of the game (`game.start` does). Tests run muted (`rebase/common/mute.py`) unless they are about sound. Never run ReDSF after a build you did not check.
4. Start the original yourself, without asking, when a measurement needs it. Look first whether the user plays; close what you started; keyboard and mouse stay the user's.
5. Commits, pushes, downloads and registry changes: only with the user's consent. **GitHub builds nothing for now: build and test on this computer, start no workflow.**
6. Unneeded files go to the Recycle Bin. Temporary files stay outside the project.
7. The plan is `docs/TODO.md` with `docs/tasks/`. A new wish goes there at once, in the user's words. What is finished goes to `docs/DONE.md`.
8. After a task update its file in `docs/tasks/` and `docs/DONE.md`, nothing else. The rest (documents, memory, Discord, checks) runs when the user types `/finish`.
9. Discord: only from `/finish` or when the user asks (`docs/discord.md`).
10. The user does not judge right or wrong; a test against the original does. "1:1" needs numbers. Look things up, do not guess.
11. The repository is public. No game files, nothing made from them, no decompiled code, no scripts of Ubisoft, also not in a package: a script makes such files on the player's PC. Name the source of code that is not ours.
12. DaVinci Resolve or the engine, never both at once. Long work on the graphics card only after asking and in small batches: it crashed the driver once.
13. Good but not 1:1: a switch in "Beyond the original", off by default (`docs/WORLD.md`).

## Where things are

`rebase/engine` the engine, `rebase/compare` the original beside ours, `rebase/code` how `Driver.exe` works, `docs/` all documents, `docs/decisions.md` why something is as it is. Steps for one kind of work: `.claude/skills/NAME/SKILL.md`, small files, also for an AI without skills.

| Command | For |
|---|---|
| `cargo check` in `rebase/engine` | mistakes in the code, in about 1 s. Before every build |
| `python rebase/try.py NAME` | how it plays, in seconds: no window, card or sound. First choice |
| `python rebase/compare/both.py NAME` | one script in the original and in ours, the differences printed |
| `python rebase/test.py --changed` | the groups of tests whose files changed |
| `python rebase/compare/shots.py` | after a change of the picture |
| `python tools/dev.py check` | documents, names and game data, before a commit |
| `python tools/dev.py` | git, what runs, stale builds, last tests |
