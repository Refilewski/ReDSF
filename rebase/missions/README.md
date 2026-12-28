# The game's original scripts without an engine

Unchanged scripts from `media/*.fchunk` run on stand-ins for the engine's functions. No graphics, sound or driving physics.

## Running it

    python run.py 150 drives     # a stand-in player drives to the target
    python run.py 150 stands     # control: the player does not move
    python run.py 150 wrong      # control: the player drives the wrong way

The first run also makes what it needs in `out/`: Lua (`lua32.exe`), the unpacked scripts, the list of cars and the list of engine functions used by the scripts (`natives.tsv`).

After each run `out/used.tsv` lists the engine functions used, how often, and whether each one works or is an empty stand-in.
`out/` is in `.gitignore`: it holds the game's bytecode.

**Reading the scripts:** `python luaread.py` writes all of them as readable Lua to `out/lua` (1597 files, 5 s); the tool `find` of MCP `dsf-code` searches them. `--check` compiles them again and compares: 9996 of 10 006 functions give the same bytecode, one is not decompiled. They are Ubisoft's: never publish them.

**The save:** `python save.py` reads the user's `autosave.dat` (money, chapter, cars, missions, statistics, settings), `save.py <file> <file>` says what differs between two. It never writes. The layout: `../FORMATS.md`, "The save". Useful for the engine later: `ProfileSettings` of the scripts are exactly these fields.

## Result

The scripts go all the way from a new save to the end of the first mission ("Exposition 01 Forty Adam Thirty") without a Lua error:

1. the game's own loader reads 469 files, then those of the chapter, 554 in all,
2. the session starts, cutscene 8, a request for the city at the start of the mission, car model 62,
3. the AI drives for 5 s, then the script gives the player control,
4. three driving targets, then the AI again, the final screen, saving, progress 1 -> 2,
5. cutscene 9 and the start of the next mission ("Exposition pre crash chase").

| Player | Mission 1 | Time in the simulation |
| --- | --- | --- |
| drives to the target | finished, the game starts the next one | 63 s |
| does not move | not finished | 150 s (limit) |
| drives the wrong way | not finished | 150 s (limit) |

So the game's scripts decide, not the stand-ins. The whole simulation takes less than a second.
Mission 2 starts but stops after a few frames (`targetstyles.lua:1001`, the marker on the chased car). Not looked into.

## How many engine functions have to be written

- All scripts together refer to 139 libraries and 1171 fields; 852 of them are described in the API list.
- Starting the game and mission 1 use 323 functions. 80 of them do something here, 243 are empty.
- Used most: zapcontroller (Shift) 35, minimap 34, GameVehicleResource 22, ProfileSettings 19.

323 is not the size of the game: later missions add chases, traffic, Shift and stunts.

## What is pretended

- The car moves in a straight line to the target, through buildings.
- `Atlas` (the road network) is one straight road along the z axis, so "in the lane" only checks z.
- Cutscenes take a second and show nothing. Dialogue, sound, instruments and the map are empty functions.
- The save exists only in memory.
- Empty functions can hide mistakes: no error does not mean that a function did what it does in the game.

## Findings

Confirmed by running the scripts (the file format is in `../FORMATS.md`):
- The engine calls `loadScripts`, `launchScripts`, `EnterSession`, then `updateLuaUserFunctions` and `updateLuaFunctions` every step. After getting into a car it calls `CallbackOnZapToVehicle`.
- Vectors have indices 0-3. For engine objects `type()` is "userdata".
- The heading is (sin h, 0, cos h).
- `withinSweptRadius(a, aBefore, b, bBefore, r)` also returns the squared distance.

Guess: a simulation step of 120 Hz and the order of the calls in it. Not compared with the running game.

A trap: the game sets `collectgarbage("setpause", 50)`, and Lua 5.1.2 can then hang in `collectgarbage("step")`. `host.lua` skips that setting.

## Sources

- Lua 5.1.2 (MIT), source in `../lib/lua`.
- API list: driversf-forza (MIT), `research/lua-api.tsv` and `research/game-lua.md`.
- Decompiled scripts from https://github.com/olanovski/dsf-decompiled were only read for orientation. Nothing from them is in this folder.
