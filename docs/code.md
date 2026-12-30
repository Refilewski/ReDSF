# The game's program: how `Driver.exe` does it (resume here for reverse engineering)

`Driver.exe` 1.04 (base 0x400000, no ASLR, Lua 5.1.2 inside) as a searchable database, and the running game under the same names.
Everything works with Claude through MCP and by hand in a console: `python rebase/code/gamecode.py` lists its commands.

## Which tool for which question

| Question | Tool (MCP `dsf-code`) |
|---|---|
| where is it? | `find ram`: our names, functions for Lua, classes, texts with who uses them, the game's scripts, our documents |
| **which code does it?** (scraping a wall, a wheel after a hit, a police chase) | `first_calls`: functions that run for the first time when the user does it |
| what does this function or object do? | `show ram.step`, `show ram`; `show game` is the map of the whole program |
| who uses this field, number, text or sound? | `uses ram+0x34`, `uses +0x58 +0x5C` (both at once), `uses p368` (a parameter of a car), `uses 0.08333`, `uses HandBrake`, `uses 0xA67235D2` |
| how does one get to the other? | `path 0x8C4840 car.engine` |
| where is such a line? | `grep extraSpeed`, in one object or everywhere |
| what is in it now, and what changes? | `live car`, `live ram.charge` for some seconds, or a look before and after (`changes`) |
| what do the scripts see: which names, values, functions? | `lua_map` once with the game in the city, then `find` and `show` know it; all of it in `lua.txt` beside the database |
| does our function give the same as the game's? | `record.py`, then `check calls` ("Recording calls") |
| what do the scripts ask of the program? | `tape.py` |
| who writes it? | `uses car.steer`: the functions with `w` |
| what did other people find out about it? | `find` and `show` say it too, under "others wrote"; whole paragraphs: `python others.py 0x8C2420`, `python others.py wall contact` |
| how does the car behave, step by step? | recordings: MCP `dsf-physics` |

**Order of work.** 1. `find` a word of the thing; Lua names of its settings usually lead straight to the object. When there is no word, `first_calls`.
2. `show` the object, then its function that runs every step. 3. `live`, before a guess about a field goes any further.
4. Write what is understood into `names.txt` **at once**: from the next question on everything shows it. 5. Write our own code, and put the address of the game's function beside it: `find` and `show` then lead to it too.

The user wants the running game asked first (2026-12-27) when the question is what writes a value or which code runs. `first_calls` and `live` belong to that.

## Names (`names.txt`)

Our own names of functions, objects and fields, with what is known about them; the format is explained at its top. The only place for such facts. A change works at once; new objects reach every page after `gamecode.py build --keep` (20 s).
`game` is the main object, `vehicle` a car in the city (700 of them always exist), `physicsCar` the same car in the physics, only for cars that are driven or hit, `car` inside it computes the driving. `ram+124*` means: the object to which the pointer at +0x124 of the ram leads.
A name with `?`, and the parts of `game`, are guesses from texts and from names for Lua.

## The database

Made by `gamecode.py build` (3.5 min, needs the Ghidra project `dsf`; with `--keep` it uses the files of the last run). It lies in `%USERPROFILE%\ghidra\index`, outside the repository: **it is the game's code, never publish it**, not even a page of it.

- 60 781 functions: 45 464 known to Ghidra, 15 341 found by `exe.py` in calls and tables. The pseudo-C of all of them; `pseudo.py` makes it readable (fields by name, virtual calls, small functions put into their callers).
- 23 553 functions belong to an object. Certain: tables of virtual functions, constructors. The rest follows from which functions get the same pointer. 1343 functions for Lua, 136 of them tied to one field, which names it.
- Limits: a path or a use through a pointer to a function is not seen. Arguments passed in registers are sometimes wrong (`in_EAX`). A big function shows 170 lines (`whole`).

Readable scripts of the game: `python ../missions/luaread.py` writes 1597 files to `missions/out/lua`.

## What other people wrote (`others.py`, 2026-12-28)

`others.db` beside the database holds the documents and sources of others, whole and cut into paragraphs that are tied to addresses of `Driver.exe`: 1734 functions have a note there, and only 58 of them had a name of ours. The user collected them in December 2026; the downloads are gone, `python others.py read <source> [file] [lines]` prints each text as it was. **These are findings of others**: check one in the code, then write it into `names.txt` with its source. The licence stands beside each source: from those without a licence we take facts, never code.

| Source | Licence | Good for |
|---|---|---|
| driversf-forza | MIT | cars, damage, lights, HUD, garage, handling: 3084 addresses, by far the most |
| driversf-forza-custom | MIT | its offshoot, 1.1.0 of 2026-12-28: escapes, staged chases, sounds: 1988 addresses, 189 of them new. Read as text, nothing of it was run |
| DriverSFDecomp (xob0t) | none (`NOTICE.md`) | 2026-12-29: notes on nearly every part of the engine: 9761 addresses. Read only: nothing of its code, headers, lists or texts goes into this repository; a rule counts once it was read in our own database |
| dsf-enhanced | MIT | distance, regions of the city, vegetation |
| MenusMaster | none | every page of the menu and HUD and its calls |
| DriverNGToolkit, toolkit-launcher | none | hooks for loading loose files and Lua |
| dualsense | MIT | what the pad feels. Some of its numbers are offsets without the base 0x400000 and land on wrong functions |
| kgv-shift | none | a prototype of Shift for another game: the order of steps |
| felony-rework, snoopii-menu, chaos-mod, demo-derby, 70s-traffic | none | which calls of the engine do what, by example: police, roadblocks, traffic, spawning cars |
| DriverSF | none | loads Lua, brings back `print` and the makers' test menu (below) |
| small-mods | none | 24 small mods (busted, camera, moods, wheels, split screen and others). `CHANGES.txt`: every line that the Lua mods change in the game's scripts. `COLLECTION.md`: what the user's collection held, and which trainer never to run |
| driver-tools (the user's), driver-tools-dev (Fireboyd78), sf-modtools | none | subtitles; containers and textures of all Driver games |
| RouteEditor, AlcatrazServer (GPL-2) | | roads for the AI; the protocol of the online game |
| forum of drivermadness.net | posts of their authors | what players and modders found out since 2008 |

A new version of a source: `python others.py add <name> <licence> <folder>` again; `--words` when it holds no addresses (Lua mods).
**Trainers are no source of addresses**: nearly all that the user found were made for an older program, and in 1.04 their addresses fall into the middle of other instructions. Only the one by CheatScapes fits: 0x6CFCF7 (the HUD reads the willpower), 0x881B58 (damage of the driven car).

## Names from cheap agents (trial of 2026-12-27)

Three Haiku agents read the pages of 348 functions of `car` and `vehicle` (315 000 characters) without our names, and named them. 40 had a name already: the blind test.

| | right | close | wrong | no answer |
|---|---|---|---|---|
| 16 known functions of the driving | 7 | 4 | 2 | 3 |
| 24 known functions for Lua, nearly all empty: nothing to see in them | 1 | 1 | 0 | 22 |
| 17 new names marked "sure" | 15 | 1 | 1 | |
| 14 new names marked "guess", drawn at random; read quickly | 7 | 4 | 3 | |

- About one guess in five is wrong, and of 308 new functions 134 got no name. What an agent calls sure is mostly right, but it is mostly small and easy.
- Mistakes come from one part taken for the whole (`car.engine` became a gearbox) and from words nearby: `zapSound` in a call became a sound.
- Kept: 163 names in `guesses.txt`, shown as "a guess, not checked". Only what was confirmed in the code is in `names.txt`.
- Cost: the 5-hour limit of the user's plan went from 1 % to 6 %, the work on `luamap.py` and the check of the answers included. Three agents used 513 000 tokens, three times the estimate.

## The running game

The user drives and starts the game, or `start_game` of `dsf-pair`. `live` only reads the memory, from outside, and does not stop the game. `first_calls` goes through the bridge of `../compare`: it puts one byte into the beginning of 40 099 functions, and the first call of each takes it out again; `end` gives the rest back.
1. `first_calls` starts it. 2. The user drives, brakes, turns, hits something else: the usual functions fall away; ask once. 3. The user does the thing; ask: the answer is a tree of new functions under those that call them. 4. `again`: do they run only then?

`lua_map` (`luamap.py`, `gamecode.py lua`) writes down everything that the game's Lua holds, under the makers' own names: tables, values, hidden variables of functions, waiting coroutines, functions with their addresses in `Driver.exe`, and which object of the program stands behind a value of Lua. It reads the memory from outside and runs nothing in the game.
It cannot give names for the inside of the engine (gears, tyres, collisions): the program holds none, only addresses.

**Tried with the real game on 2026-12-27** (in the city, the Shift view, no car): 72 710 values in 0.7 s, the same number of globals and functions as the game itself counts. 2824 functions of the program are in it, 1628 of them unknown to the database before; 1895 have one name from the makers (`RaceManager.CreateRace`, `performance.SetEnableCarDamage`), which `show`, `find` and every page of pseudo-C now use.
Also in it: places of collectables, dares and missions, all moods as numbers, values of vehicles, felony, goals, menus. A name like `registry[84]` holds only for that run of the game.

**The makers' own test menu is still there** (2026-12-28, a hint from the forum): `configuration/gamepausemenu.lua` has pages for choosing a chapter, starting missions, cutscenes and tutorials, cheats, spawning police, switching off the HUD, the picture's effects, people and felony. Its tables are alive in the running game (`addPauseMenu<menus>` in `lua.txt`), so an entry's `action` can be called through `lua` of `dsf-pair`. The program still calls the function `OnDebugMenuDraw` of Lua (0x60A260), which no script defines. `TriggerPauseMenu()` opens it and `clearPauseMenu()` closes it, `flagGameDevMenu()` at the start brings the choice of a configuration (from the source of DriverSF). It stays invisible: the functions that write its lines (`Development.add2DText`, 0x60B380, and its neighbours) are empty in the released program; DriverSF draws them itself. Not tried in the game.

**`live` and `first_calls` work with the real game since 2026-12-27.** What it showed: `car` led to a wrong object (two had been taken for one; corrected in `names.txt`), and `first_calls` closed the game, because 424 addresses in tables were texts and not functions. `live.safe` leaves them out; since then 35 000 functions waited through six drives without harm.
Good practice: a clean drive first and look at the table of `drive` for jumps of the heading (a wall was touched). Leave out 0x900000-0xB00000, the library for the network, which works by itself at any time.

## Recording calls with Frida (2026-12-30)

`frida` 17.32.3 from PyPI (wxWindows licence, installed with the user's consent) hooks functions of the running game from Python and JavaScript, beside our bridge. Recordings lie in `code/out/calls`, never in git.

- **`record.py`: functions of the program.** `python record.py play wall contact.solve car.step --runs 2` plays a script of `both.py` in the original and keeps every call: arguments, what they point at before and after, answer, caller, time. `show`, `show FILE 7` (one call), and `apart` (two runs of the same drive: the first call that is no longer the same, and which fields). Descriptions such as `car.step(this:0x1400*,a1:4,x:f)` stand in its head. Test: `check_record.py`.
- **Our code on the same input:** `check calls FILE` in Rust. First case: **4748 calls of `contact.solve` 0xC05F90 in two drives into a wall, `law` in `vehicle.rs` gives the same push in every one** (none further off than 0.1 %; with 1 % less friction put in on purpose 1271 are). So the law of the blow is right, and what differs along a wall is what goes into it.
- **`tape.py`: what the scripts ask of the program** (GPT, 2026-12-30; tried by Claude in the game). Every call from Lua of a function of the program with arguments and answer: `tape.py for 14`, `show`, `count`. During a police chase 185 764 calls in 14 s, none lost, a call put in on purpose (`math.abs(-713.25)`) found with its answer. `[DSF]` marks what our bridge asked. `--limit N`: at most N of each function. No dare or mission has been taped yet. Test: `check_tape.py` (needs Node).
- **Recording does not disturb the drive:** on the plate (`compare.md`) three drives with the recorder and one without end within 0.3 m of each other after 8.5 s; a second one without it ended 4 m away, the game's own chance.
- **`fieldwatch.py`, `writers` of `dsf-code`: who writes this field, live** (GPT, 2026-12-30). A place such as `car+0x54` and a few seconds: every instruction that wrote there, how often, with its function and the value. In the game `car+0x54` led to 0x8B1A88, 60 times in 2.5 s; the game lived on. Test: `check_fieldwatch.py`.
- **`proof.py`: how sure is a name** (GPT, 2026-12-30). Lines `#proof` in `names.txt` say read, seen or tested, with date, test and our function; `show` of `dsf-code` prints the state. When our function changes, "tested" falls back until the test has run again: `proof.py check`, and `proof.py set NAME tested "TEST" FILE:FUNCTION` afterwards. Test: `check_proof.py`.
- `Interceptor` on `contact.change` 0x894600 and `contact.corner` 0x894060: the corner changed nothing in 1065 calls (2 of 397 the day before), the change 704 times. A contact is 0x310 bytes. Both are cdecl.
- `setHardwareWatchpoint` tells the address of the instruction AFTER the write; only four such traps exist.
- The bridge must have its own hooks in first (the tools see to it): it refuses a function whose first bytes Frida has changed. Never replace `Present` of the device: the bridge kept the stand-in, and the screen stood still until the game was started again (2026-12-29).

## Ghidra

Needed only to change the project or for what the database does not hold. bethington/ghidra-mcp 7.2.0 (Apache-2.0), project `dsf`:
`ghidra/server.ps1` (about 5 s, no window, 127.0.0.1 only), then `connect_instance project=dsf` and `get_functions function=0x… fields=decompiled_code,callers`. The end: `server.ps1 -Stop` (saves) or `-Stop -Discard`. While it runs, `gamecode.py build` cannot open the project.
**Do not use `--expose facade`**: it turns an unknown tool name into a similar one, and that is how `decompile_function` deleted a function. Copies of the project from before: `%USERPROFILE%\ghidra\dsf-kopia-2026-12-25` and, before the missing functions were put in, `dsf-kopia-2026-12-27`.
A new project from `Driver.exe`: `ghidra/index.ps1 import` (long). Any other binary: `import_file` of MCP `ghidra`.

## Files

`gamecode.py` the database and its commands, `pseudo.py` readable pseudo-C, `exe.py` functions, tables and classes in the file, `asm.py` assembly, `live.py` the running game, `luamap.py` what its Lua holds, `others.py` what other people wrote, `guesses.txt` names that nobody checked, `mcp_server.py`, `ghidra/` (`index.ps1`, `Index.java` called by `build`).
Test: `python check.py`, also `python ../test.py code`. Without the database it only tries `pseudo.py`.

## Next

1. **Turning along a wall**: `contact.corner` 0x894060 is not in our engine, but it hardly ever acts ("Frida" above). So compare the recorded calls of `contact.change` 0x894600 with ours. `physicsCar.hit` 0x886370 comes after the blow
   The drive: (-432.7, 2009.1), heading 150, throttle 2.6 s, then 3.5 s with the wheel at 0.3. The game's heading ends at -1 to -42, ours at 84.
2. **Names from cheap agents**: the user decides whether it goes on (traffic, police, damage), see the section above. `lua_map` has given 1895 certain names for nothing, so agents are only worth it for what Lua does not reach.

**Particles** (2026-12-28): `python effects.py [part of a name]` prints the settings of all 299 effects of the game (smoke, sparks, water, glass, explosions) with the makers' own names: how many a second, size, life, colours over time, wind. Until then our smoke was made up; the exhaust is the first effect taken from there.
