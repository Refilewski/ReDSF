---
name: driver-sf
description: How to work on Driver San Francisco in this folder, for both projects - graphics (mod - FSR, NR, AO, GI, SSR, HD textures, menu) and rebase, formerly remaster (new engine, engine, physics, logger, Lua). Use it when the user says "kontynuuj", "wznów", "wznów m5", "odpal grę", "włącz logger", "x32dbg", "kto to zapisuje", "test w grze", "sprawdź logi", "wgraj", "cofnij", "co dalej", "zapisz stan", "zdjęcia do readme", "wydanie", "release", or asks for a change in the graphics, physics or engine of this game.
---

# Working on Driver San Francisco

Facts and paths are in the `CLAUDE.md` and `STATUS.md` files. Here is only the order of work. Documents are written in English, answers to the user in Polish.
`ROOT` = the folder with `START-GAME.bat`, `GAME` = `ROOT\Driver San Francisco`.

## 1. Start

1. `python tools/dev.py`: git, what is running, mods on or off, stale builds, last tests, next step.
2. Choose the project and read only its files:

| The request is about | Read, in this order |
|---|---|
| how the game looks, FPS, NR, effects, textures | `mod/CLAUDE.md`, `mod/STATUS.md` |
| the new engine, driving, collisions, Lua, the logger | `rebase/CLAUDE.md`, then the README of the folder it names |
| a film, editing, DaVinci Resolve | the skill `davinci-resolve` |

Only "kontynuuj" without a project: take the one from the last conversation or memory. If that is not clear, ask.
Do not read the archive `mod/backups/md-*` without need.

## 2. A change

1. Do the smallest thing that can be judged in the game or in a test. Graphics: start weak and protect the warm, hazy mood.
2. Before a change of the engine's picture: `python rebase/compare/shots.py --save`, then the steps in "The engine's picture" below.
3. After a change, without the game:

| Changed | Run |
|---|---|
| rebase | `python rebase/test.py --changed`; the engine's picture also `python rebase/compare/shots.py` and look at its sheet |
| mod | `mod/tools/build-mod.ps1` (13 tests), `build-helper.ps1` for the helper |
| names, documents | `python tools/dev.py check` |

4. Installing in the game (mod only): `mod/tools/install-postfx-test.ps1`. It makes a copy and an `undo.ps1` in `GAME\_backup`.
5. Commit and push only with the user's consent, after `dev.py check`.

### The engine's picture

1. **Look first**: the same views before and after, side by side: street, car from the front, hills, night in rain, bridge. A picture without a window: `ReDSF.exe --shot p.png --size 2560x1440 --place 1 --style "look=modern quality=max hour=night rain=1"`.
2. **Measure**: the same command with `--frames 60` writes the card's time and its parts. Compare old and new in one session, at High, Ultra and Max.
3. Original and Console are measured against the game: in `shots.py` their 6 pictures must stay at 0.0000. When the change of Modern is right, `shots.py --save`.
4. Rays: an effect that is not seen from the chase camera is not worth its time.
5. Pictures for README.md only through `python rebase/compare/gallery.py`: it signs them (style and settings upper left, ReDSF lower right; nothing on pictures of the real game) and makes `slider.html`. Look at every picture before it goes public.

### A release

`python rebase/release.py` (version in `engine/Cargo.toml`), `python rebase/engine/check_first_start.py`, all tests, commit and push, then `gh release create v<version> <zip>`. Only with the user's consent. Never the packed exe with the game inside (`--pack`), `hd/` or `nr/`.

## 3. A test in the game

The user drives. Do not send keys or mouse. First make sure that the user is at the computer.

| What | How |
|---|---|
| rebase, comparison with our engine | MCP `dsf-pair`: `start_game` (copies the saves itself), `car`, `teleport`, `photos`, `drive`. The mods must be off. Description: `rebase/compare/README.md` |
| rebase, recording physics | the user starts `rebase/record.bat`: saves, game, logger, a summary at the end |
| mod | the user starts `START-GAME.bat` (NR strength, with a copy of the saves), or Claude: `python -c "import sys; sys.path.insert(0, 'rebase/common'); import game; print(game.start('test'))"` |

Say in a few points what to check and with which key, then wait for the user's word. Close the game only when asked. Read the logs from that start on, and keep what the logs show apart from the user's verdict on the picture.

**Recording physics:** `Driver.exe` starts twice, the first process goes away after about 20 s. The user drives the Challenger; F8 puts a mark before each try. Afterwards MCP `dsf-physics` (`summary`, `series`, `events`) or `python rebase/physics/dsflog.py`. Before using the numbers: a step is about 40 ms, agreement 1, the car recognised. Roles of fields with "?" are guesses.

### x32dbg: who writes this in the running game

The user wants it **first**, before Ghidra, when the question is what writes a value or which code runs.

x64dbg is in `%USERPROFILE%\x64dbg` (outside the repository). `python rebase/physics/x32dbg/build.py` restores its plugin and settings; test without the game: `python rebase/test.py x32dbg` (about 1 min, opens a window).
Use addresses from Ghidra as they are: base 0x400000, no ASLR. Numbers in x32dbg are hexadecimal.

| What | MCP `x32dbg` | By hand, in x32dbg's command line |
|---|---|---|
| attach to the second process | `attach` (refuses a process younger than 25 s) | File → Attach, a `Driver.exe` running for more than 25 s |
| breakpoint at an address | `breakpoint address=0x8C0DF0` | `bp 8C0DF0` |
| who writes a field | `breakpoint address=… kind=write stop=false`, then `log` | `bphws ADDRESS, w, 4` |
| log without stopping | `breakpoint address=… log="throttle={f:ecx+C8}"`, then `log` | `bplog ADDRESS, "text"` and `bpcond ADDRESS, "0"` (hardware: `bphwlog`, `bphwcond`) |
| the end | `detach` | `bc`, `bphc`, `run`, `detach` |

- At most 4 hardware breakpoints at once. A write is caught afterwards: the instruction **before** EIP did it; the server already allows for that.
- By hand change breakpoints only while the game is stopped, or they can stay in a thread and crash the game after detaching. The MCP pauses by itself.
- x32dbg remembers breakpoints between sessions: `attach` warns about them, `detach` removes them.
- Every hit slows the game down. Do not log functions called thousands of times a second.

## 4. How to find things out

Partly chosen from the add-on `universal-modder` (MIT).

- **Read, do not guess**: the reference is the game's code, its data or a measurement in the running game. The same mistake three times: stop, write down what is known and change the approach.
- **Physics**: before a number from the game goes into the code, find its unit, its **meaning** and where `Driver.exe` uses it. Traps: damping as a coefficient and not a fraction; the middle of the wheel instead of where the tyre touches; suspension travel different down and up.
  Measure first, then change one constant at a time and drive the same route. The game counts in float32 (`0.2f` is not `0.2`), and controls may work only in the next beat.
- **A test must be able to fail**: run a new test on a deliberately broken version too. Zero comparisons made is an error, not a pass.
- **File formats**: a reader must get through all files of the game without an error, and before writing own files read → write → read must give the same. Look at the result as a picture.
- **Motion vectors** (FSR, DLSS 5, frame generation), when the picture smears or is soft. Check in order: unit and sign, the Y axis, reversed depth, camera matrices without jitter, sizes of textures in each frame, reset of the history after a teleport and a camera cut.
- **Pictures from the game**: with Windows Auto HDR on they come out too bright, so they are no good for comparing colours. Look at them at a third of the size, use the full size only for measuring.
- **Old forums about formats**: XeNTaX and ZenHAX are on archive.org. Descriptions may be read; do not download stolen code, SDKs or game files.
- **Notes about other games and techniques** (the add-on is off here, its files are on the disk): search in `%USERPROFILE%\.claude\plugins\cache\universal-modder\universal-modder\*\knowledge`.

## 5. When something breaks

Close the game and run `undo.ps1` from the newest `GAME\_backup\<label>-<date>\`. Do not repair blindly in the game's folder.

## 6. Finishing (always, also before a break)

1. Update the state **in place**: `mod/STATUS.md`, or the README in the rebase folder you worked on and the table in `rebase/CLAUDE.md`. Correct old sentences instead of adding a diary. Each piece of information has one place.
2. Write down what works, what was not checked, the user's verdict in their own words and one next step.
3. Clean up after yourself: test results, working pictures. Other people's or unclear files go to the Recycle Bin only with consent. Do not touch `_backup` in the game or copies of the code.
4. `python tools/dev.py check`.
