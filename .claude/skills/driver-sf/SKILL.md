---
name: driver-sf
description: How to work on Driver San Francisco in this folder - rebase, formerly remaster (new engine, physics, logger, Lua, reverse engineering of Driver.exe). Use it when the user says "kontynuuj", "wznów", "wznów m5", "odpal grę", "włącz logger", "Ghidra", "kto to zapisuje", "jak gra to robi", "znajdź w kodzie gry", "inżynieria wsteczna", "test w grze", "sprawdź logi", "wgraj", "cofnij", "co dalej", "zapisz stan", "zdjęcia do readme", "wydanie", "release", or asks for a change in the graphics, physics or engine of this game.
---

# Working on Driver San Francisco

Facts, paths and rules are in `AGENTS.md`, `rebase/CLAUDE.md` and in `docs/`. Here is only the order of work. Documents are written in English, answers to the user in Polish.
`ROOT` = the main folder, with `docs/TODO.md`; `GAME` = `ROOT\Driver San Francisco`.

## 1. Start

1. `python tools/dev.py`: git, what is running, mods on or off, stale builds, last tests, next step.
   Then `docs/TODO.md`: the plan in waves; for "kontynuuj" and "co dalej" take the first open point.
2. Read only the files of the subject:

| The request is about | Read, in this order |
|---|---|
| the new engine, driving, collisions, Lua, the logger | `rebase/CLAUDE.md`, then the document in `docs/` it names; for the engine only the one file of the subject |
| how the original game does something, a value in the running game | `docs/code.md` |
| a film, editing, DaVinci Resolve | the skill `davinci-resolve` |

The graphics mod for the original game is not here any more (`ROOT/../ReDSF-mod`, not developed).

## 2. A change

1. Do the smallest thing that can be judged in the game or in a test. Graphics: start weak and protect the warm, hazy mood.
2. Before a change of the engine's picture: `python rebase/compare/shots.py --save`, then the steps in "The engine's picture" below.
3. After a change, without the game:

| Changed | Run |
|---|---|
| rebase | what the change needs, by your own choice (`AGENTS.md`, "Working within limits"): `python rebase/test.py --changed` or single tests; the engine's picture also `python rebase/compare/shots.py` and look at its sheet |
| how it plays (Shift, horn, police, cars) | `python rebase/try.py [word]`: no card, no window, no sound, seconds. A new behaviour gets its script in `rebase/compare/plays` |
| names, documents | `python tools/dev.py check` |

4. Commit and push only with the user's consent, after `dev.py check`.

### The engine's picture

1. **Look first**: the same views before and after, side by side: street, car from the front, hills, night in rain, bridge. A picture without a window: `ReDSF.exe --shot p.png --size 2560x1440 --place 1 --style "look=modern quality=max hour=night rain=1"`.
2. **Measure**: the same command with `--frames 60` writes the card's time and its parts. Compare old and new in one session, at High, Ultra and Max.
3. Original and Console are measured against the game: in `shots.py` their 6 pictures must stay at 0.0000. When the change of Modern is right, `shots.py --save`.
4. Rays: an effect that is not seen from the chase camera is not worth its time.
5. Pictures for README.md only through `python rebase/compare/gallery.py`: it signs them (style and settings upper left, ReDSF lower right; nothing on pictures of the real game) and makes `slider.html`. Look at every picture before it goes public.

### A release

`python rebase/release.py` (version in `engine/Cargo.toml`), `python rebase/engine/check_first_start.py`, all tests, commit and push, then `gh release create v<version> <zip>`, then `python tools/redsf_bot.py --send` (`#download` on Discord follows the latest release). Commit and push before the build, otherwise the logs of the release call its code MODIFIED (`origin.rs`). Only with the user's consent. Never the packed exe with the game inside (`--pack`), `hd/` or `nr/`.

## 3. A test in the game

The AI starts the game by itself whenever it needs it (`AGENTS.md`, rule 4) and drives through the tools below, never with keys or the mouse. Look first whether the user plays already. For a judgement by hand the user drives.

| What | How |
|---|---|
| how the original behaves, and whether ours does the same | `python rebase/compare/both.py NAME` or MCP `play`; back to a place or a situation in a second: `situation`; slower or faster: `pace` |
| rebase, comparison with our engine | MCP `dsf-pair`: `start_game` (copies the saves itself), `car`, `teleport`, `photos`, `drive`. The mods must be off. Description: `docs/compare.md` |
| rebase, recording physics | the user starts `rebase/record.bat`: saves, game, logger, a summary at the end |
| only the game, with a copy of the saves | `python -c "import sys; sys.path.insert(0, 'rebase/common'); import game; print(game.start('test'))"` |

Say in a few points what to check and with which key, then wait for the user's word. Close the game only when asked. Read the logs from that start on, and keep what the logs show apart from the user's verdict on the picture.

**Recording physics:** `Driver.exe` starts twice, the first process goes away after about 20 s. The user drives the Challenger; F8 puts a mark before each try. Afterwards MCP `dsf-physics` (`summary`, `series`, `events`) or `python rebase/physics/dsflog.py`. Before using the numbers: a step is about 40 ms, agreement 1, the car recognised. Roles of fields with "?" are guesses.

**Which code does it, what is in a field:** `first_calls` and `live` of MCP `dsf-code`. The user wants the running game asked first, before reading the code. How: `docs/code.md`.

## 4. How to find things out

Partly chosen from the add-on `universal-modder` (MIT).

- **How the game does it** (`docs/code.md`): `find` a word → `show` the object and its function → `uses` for the rest; no word: `first_calls`. A guess about a field is checked with `live` before it goes into the code.
  What is understood goes into `rebase/code/names.txt` in the same step, with a remark, and the address of the game's function beside our own code. Otherwise the next session pays for it again.
- **DriverSFDecomp feature by feature** (the user, 2026-12-29): it is not worked through as a whole. Before building something that the original has, look up its part (`python rebase/code/others.py word word` or `0xADDRESS`; the clone is `ROOT/../DriverSFDecomp`, start with `research/`). It only shows where to look: read each rule again in our own database or measure it (it has been wrong), otherwise mark it "from someone else's documentation, not confirmed". Copy no code, headers, lists or descriptions, also not translated line by line; own words, xob0t named as the source. What is confirmed goes into `names.txt` and the document in the same step.
- **Read, do not guess**: the reference is the game's code, its data or a measurement in the running game. The same mistake three times: stop, write down what is known and change the approach.
- **Physics**: before a number from the game goes into the code, find its unit, its **meaning** and where `Driver.exe` uses it. Traps: damping as a coefficient and not a fraction; the middle of the wheel instead of where the tyre touches; suspension travel different down and up.
  Measure first, then change one constant at a time and drive the same route. The game counts in float32 (`0.2f` is not `0.2`), and controls may work only in the next beat.
- **A test must be able to fail**: run a new test on a deliberately broken version too. Zero comparisons made is an error, not a pass.
- **File formats**: a reader must get through all files of the game without an error, and before writing own files read → write → read must give the same. Look at the result as a picture.
- **Motion vectors** (FSR, DLSS 5, frame generation), when the picture smears or is soft. Check in order: unit and sign, the Y axis, reversed depth, camera matrices without jitter, sizes of textures in each frame, reset of the history after a teleport and a camera cut.
- **Pictures from the game**: with Windows Auto HDR on they come out too bright, so they are no good for comparing colours. Look at them at a third of the size, use the full size only for measuring.
- **Old forums about formats**: XeNTaX and ZenHAX are on archive.org. Descriptions may be read; do not download stolen code, SDKs or game files.
- **Notes about other games and techniques** (the add-on is off here, its files are on the disk): search in `%USERPROFILE%\.claude\plugins\cache\universal-modder\universal-modder\*\knowledge`.

## 5. Finishing (always, also before a break)

1. `docs/TODO.md` first: tick what is written, add what is left and every new wish, move waves only at the user's word. Then update the state **in place**: the document in `docs/` of the rebase folder you worked on and the table in `rebase/CLAUDE.md`. Correct old sentences instead of adding a diary: what is done leaves "Next". Each piece of information has one place.
2. Write down what works, what was not checked, the user's verdict in their own words and one next step.
3. Clean up after yourself: test results, working pictures. Other people's or unclear files go to the Recycle Bin only with consent. Do not touch `_backup` in the game or copies of the code.
4. `python tools/dev.py check`.
