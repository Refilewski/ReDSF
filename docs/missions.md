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

**The save:** `python save.py` reads the user's `autosave.dat` (money, chapter, cars, missions, statistics, settings), `save.py <file> <file>` says what differs between two. It never writes. The layout: `FORMATS.md`, "The save". Useful for the engine later: `ProfileSettings` of the scripts are exactly these fields.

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
Mission 2 (`lua32.exe host.lua 150 drives mission2`) runs from 63.1 to 127.5 s since 2026-12-30 and stops at `world.lua:311`: `withinSweptRadius` gets no radius from `goals.lua:521`. The game's own (0x650190) takes 0 for a missing number, compares with `<` (ours `<=`) and always returns the squared distance too (read in the program). Not built in yet.
Before, it stopped at `targetstyles.lua:1001`: nobody told the scripts which height of Shift was reached (0x7C4B10), so `lightTrailZapState` stayed `false`. Found by a second AI (the user's ChatGPT), read and run again here.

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

Confirmed by running the scripts (the file format is in `FORMATS.md`):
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

## Dares and activities: how the game judges them

Read on 2026-12-29 by GPT (Codex) in the game's own scripts and in our database, with xob0t's DriverSFDecomp as the signpost; Claude read some of the rules again (speed, driving against the traffic, earned money, the balance, the rewards) and found them right. **Read, not measured in the running game, and not in the engine yet.** The scripts as text: `python luaread.py`, then `gamelogic/goalsystem/goals/daregoals.lua`, `goals.lua`, `scoring.lua`, `daresystemmanager.lua`, `dareprogression.lua`.

**Offered:** a sign on the map with a radius of 30 m, "near" is 25 m unless said otherwise. A dare is unlocked by its chapter and is not shown once it is done. No prompt online, in Shift, in a cutscene or while another task runs.
**Run:** the conditions of a dare are a chain. The next begins when the one before is met, and the earlier ones are still watched: when one breaks, all later ones begin anew with empty counters. So a broken condition costs the try, not the dare.
**Lost:** only by the time limit, when there is one. It begins with the first progress, not with the sign, and stops when the progress is gone. After the loss about 600 steps to try again.
**Won:** 1000, 1000, 3000, 5000, 10,000, 15,000, 20,000 and 30,000 for chapters 0 to 7, only the first time; the count and the unlocking of abilities also only then. The reward is shown after 2 s and goes after 5.

**Read again on 2026-12-30** (Timmy, the user's ChatGPT; checked by Claude): the scripts' own table has exactly 80 dares, 49 stunts and 31 of speed, by chapter 0 to 7: 1, 11, 12, 12, 12, 12, 12, 8. The game's own `goalsystem.lua`, run alone, does what "Run" says: after A, B, C a break of A leads back to A and clears B and C, and meeting all again counts once.
A timer has two meanings: a limit after which the dare is lost, or (`timerComplete`) how long something must be held. Do not take every timer for a limit.
A jump is the straight distance from the take-off, begins only when the car stands upright enough (its up points up by at least 0.5) and is told from 1 m on; 3 m more in one step end it (0x787DC0). Jumping off a car asks for more than 22.5 m/s of the own speed and more than 13.5 m/s against that car (0x7896F0); a dare sets the second to 10 (0x78B650). m/s after the program, not measured.

| Kind | What counts |
|---|---|
| Jump, one | metres of this jump and what landing has credited since the start, whole metres rounded down; only after landing |
| Jumps, sum or number | landings within the time; the number does not ask how long they were |
| Drift | one single slide at least as long as asked, judged when it ends; short ones are not added |
| Near misses, overtaking | one counter; the same direction needs more than 20 mph of difference; none off the road or just after a crash |
| Speed | the shown speed (m/s × 2.236), more than asked; held for a time: the time begins anew when it drops |
| Acceleration | armed below the lower speed, done at the upper; Shift, the wrong camera or a forbidden boost disarms it |
| Speed in several cars, tow truck | different cars, not the same one twice; the truck must be towing |
| Against the traffic | on a road with lanes and against them; a crossing may continue it; 1.5 s away from it begins anew |
| Distance | the way in metres outside Shift; changing cars does not count as way; losing the asked camera clears it |
| Jumping over or off cars | two separate things: off a car, and over one |
| Riding on a car, under a trailer | time since the contact; each own car once |
| Breaking things | by kind or group, some only in alleys |
| Hitting cars | different cars, trailers too |
| Earning | what was gained since the start without tokens and garages; spending does not lower it |
| Without a hit | any hit of the asked kind takes the later conditions back |

**Activities:** three seconds of countdown. In checkpoints and smash the reward is a meter that runs down and is filled by gates or things broken; empty means lost, too much damage too, and what is left of it is the pay. The others pay by chapter. They pay every time, not only the first.
**After a cutscene:** back in the car, the traffic ahead is cleared and the car cannot be damaged for a moment.
**Open:** the exact geometry of jumps and the unit of the speed when jumping off a car lie in the program below the scripts; the 30 for chapter signs and the 600 steps were not measured.

## How well the scripts are read back (2026-12-28)

Astra's questions about `luaread.py`, checked by Claude on all 1598 scripts and 10 006 functions:

| Question | Answer |
|---|---|
| Several versions of one script | Confirmed: 92 paths in more than one package, 13 of them differ, always in the instructions and not only in names or lines. Among them the two first missions, whose copies in `ScriptsTutorials` are other versions than in `ScriptsChapter1` |
| Does the search hide the second version? | It did. `luaread.py` now shows every version that differs, and `--check` names the package |
| Does the failed function still compile? | Yes, as an empty one: `logic/raceactivitylogic.lua`, line 197 (101 instructions become 1), because the list of instructions is written as remarks. It is counted as a difference, so nothing was hidden |
| The other nine differences | Two have the same instructions or a different order of constants only (`mfeedback.lua`, `tutorial_mission_02_ram.lua`: nothing wrong in the text), the rest are branches the reader does not rebuild (`or`/`and` before a jump, code after a jump). List below |
| Do equal instructions hide other differences? | No: parameters, `...`, upvalues and the nesting agree in every function, and all constants bit by bit |
| Scripts without names and lines | The list of instructions stopped with an error; repaired. The game has no such script |
| Which version does the game load when two packages are active? | **Not checked**: needs a mission started in the game |
| Why does mission 2 stop at `targetstyles.lua:1001`? | Answered on 2026-12-30: the scripts were never told the height of Shift (above) |

The functions that differ after compiling again (`python missions/luaread.py --check`):

| Script | Function start |
| --- | ---: |
| `hud/tutorialmission01boosthud.lua` | 19 |
| `logic/collateraldamagelogic.lua` | 536 |
| `gamelogic/activechallenges/system/mfeedback.lua` | 336 |
| `gamelogic/challengesystem/system/spawnsupport.lua` | 53 |
| `gamelogic/phasemanager/system/phasemanagercore.lua` | 185 |
| `gamelogic/player/localplayer/camerasupport.lua` | 23 |
| `visuals/camera/cameras/intelligentcamera/icaminterface.lua` | 235 |
| `logic/raceactivitylogic.lua` | 197 |
| `logic/tankeronfireactivitylogic.lua` | 462 |
| `tutorial_mission_02_ram.lua` | 0 |
