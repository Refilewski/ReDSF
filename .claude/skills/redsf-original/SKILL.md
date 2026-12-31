---
name: redsf-original
description: Finds out how the original Driver San Francisco does something - in Driver.exe, in its Lua scripts or in the running game - and brings it into ReDSF 1:1. Use it for "jak gra to robi", "znajdź w kodzie gry", "kto to zapisuje", "Ghidra", "inżynieria wsteczna", "odpal grę", "test w grze", "1:1", or before building anything the original has.
---

# How the original does it

Order: ask the running game, then the code, never guess. Details of every tool: `docs/code.md`, "Which tool for which question".

1. **Is it known already?** Search `rebase/code/names.txt`, `docs/` and `python rebase/code/others.py WORD` (or `0xADDRESS`), which searches what other people wrote.
   xob0t's DriverSFDecomp (`../DriverSFDecomp/research`) only shows where to look: it has been wrong. Read each rule again in our own database or measure it; otherwise mark it "from someone else's documentation, not confirmed". Copy no code, lists or descriptions; name xob0t as the source.
2. **What happens in the game:** `python rebase/compare/both.py NAME` plays one script in both. A new behaviour gets a script in `rebase/compare/plays`. Back to a place in a second: `situation`; slower or faster: `pace`.
3. **Which code does it:** `find` a word, `show` the object and its function, `uses` for the rest; no word: `first_calls` for the program, `first_lines` for the scripts. A guess about a field is checked with `live`, who writes it with `writers` (MCP `dsf-code`).
4. **Write it down in the same step:** the name and a remark into `rebase/code/names.txt`, the address of the game's function beside our own code. Otherwise the next session pays for it again.
5. **Build it**, then compare by numbers. A test must be able to fail: run it on a deliberately broken version too. Zero comparisons made is an error, not a pass. The original's own function answers any input without the game: `rebase/code/alone.py`.

## Starting the game

Look first whether the user plays. The mods must be off. The tools copy the saves, mute the sound and close the game: `both.py`, or MCP `dsf-pair` (`start_game`, `car`, `teleport`, `photos`, `drive`). Only the game, with a copy of the saves:

`python -c "import sys; sys.path.insert(0, 'rebase/common'); import game; print(game.start('test'))"`

`Driver.exe` starts twice; the first process goes away after about 20 s. A script that opens ReDSF calls `mute.mine()` first; by hand run `python rebase/common/mute.py ReDSF.exe` beside it. With sound only for tests of sound: `DSF_SOUND=1`.
