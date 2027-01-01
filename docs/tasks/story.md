# Missions, the story, everything to play

Historical planning notes below describe the earlier engine. What is built: the last chapter. Facts: ../missions.md.

Counted in the game's own scripts on 2026-12-28 (`gamelogic/progression/data`, `ScriptsCompetitive`, `ScriptsSplitScreen`):

| | In the original | In ReDSF |
|---|---|---|
| Story | 65 missions and tutorials in a prologue, 7 chapters, a finale and an epilogue | none; the script of the first one runs to its end alone, without the engine (`../missions.md`) |
| Challenges | 36: 12 races, 7 stunts, 5 time trials, 2 escapes, 2 drifts, 8 action (13 of them out of films, for the tokens) | none |
| Activities | 50: 12 takedowns, 10 races, 10 stunts, 9 checkpoints, 5 team races, 4 escapes | none |
| Dares | 80: 49 stunts, 31 of speed | 17, from the menu |
| Film tokens | 130 | all 130, they only pay money |
| Garages | 10 | all 10, without upgrades |
| Moods | 19 | all 19; outside the story only by hand |

- [ ] An engine for the original missions (`rebase/missions/`; mission 1 runs to its end on stand-ins)
- [ ] Mission 2 runs to 127.5 s and stops at `world.lua:311`, a radius that is missing (`../missions.md`)
- [ ] Which version of a script the game loads when two packages hold different ones (13 of 92 paths, among them both first missions): look in the running game when a mission starts (`../missions.md`)
- [ ] The order that costs least: dares (80, in free driving, small goals), then activities, challenges, the story. **How the game judges every kind of dare and pays activities was read on 2026-12-29** (`../missions.md`, "Dares and activities"; the list of all 80 with their conditions and numbers comes out of `dareprogression.lua`, 2026-12-30): ready to be built, a chain of conditions fed by a table, first those that ours can count already (jump, drift, speed, near misses, distance)
- [ ] The flashes of the minimap's frame (`minimap_flash_*`): in the game's scripts only the mission "Exposition takedown the getaway" (`iMinimap_flash` 2) and, for 4 s, the start of a chapter before Takedown is unlocked (4, until the map is unfolded) switch them on; an ordinary chase does not
- [ ] A car's own limit of damage (0x8D11C0, read 2026-12-29): with a bit set it is never damaged beyond its own number, so a mission can keep it from being wrecked. Ours has always 1 (`damage.rs`)
- [ ] What the first simple mission needs from the engine (GPT 2026-12-29, from the game's scripts): players, cars and places that stay valid, a clock, a queue of callbacks; tasks begin in group 1 and report single goals and their end apart, with the condition that ended them; a failed task alone does not end the mission; the callback of the result runs even when no result is shown. First test: the garage tutorial (`tutorialgarage.lua`)
- [ ] Doors of abandoned cars (0x77ADA0 by 0x77FD60, confirmed in our database 2026-12-29): when the car appears, front left and front right each open fully with a chance of 40 %
- [~] **Red lights after the game** (2026-12-31, `roads.rs` `clock`, tests `roads::lights`): the lights are now read from AIEX 0x100 (1908 records of 64 bytes, each sits exactly on the road end named at +0x34; phases at +0x20..+0x2C; +0x30 is 0 or -13 and says which of the two directions). Ours puts lights only where the game has them: 472 crossings, 1362 ends on roads for cars. Every record in the file has the same 10, 3, 10, 3 s, so per-crossing times change nothing yet. Longest stop in `check roads` fell to 25 s (was 47). `check roads` passes again: a pushed car with one corner over the edge of a deck sank through it (the freeway near (-1716, -3935)); now it sinks only down to the ground under its middle (`traffic.rs` `slide`). Queues coming off smoothly: not done
- [ ] Hints from xob0t's notes, **still not confirmed** after a second look: people look around 20 times a second and flee in one of eight directions (what runs every 50 ms is their animation, 0x576510)
- [ ] Cutscenes (the reader is there, `../film.md`; what is missing: the list in the film engine below, step 6), then the whole story
- [ ] With it: several saves and copies of them, difficulty, cars that are locked

## Pull request 13 (masterpasta2009, Lewis Vigus)

Rewritten and merged by hand on 2027-01-01: what was good (reading the game's scripts, roads, rays) is in, see the last chapter. Its audits "180/180" and "80/80" proved only that a mission starts. The speed it gave to the scripts was 2.236 times too high; the same mistake is still in `rebase/missions/world.lua`. The request is still open on GitHub: nothing was answered there.

## How dares could be built (proposed 2026-12-31, not agreed to)

For them: played in free driving, without scripts of missions, cutscenes or actors; the rules are read (`../missions.md`, "Dares and activities"); jump, drift, near miss and overtaking are counted already (`stunts.rs`), money, signs and saving exist (`goals.rs`, `progress.rs`); the list of 80 can come from the player's own copy (`media.rs` reads tables out of compiled scripts). Activities and challenges need the same chain of conditions. Against: players ask for the story first.

1. Read the 80 entries of `dareprogression.lua`; a test counts 49 stunts and 31 of speed, by chapter 1, 11, 12, 12, 12, 12, 12, 8.
2. The chain of conditions as a module of its own without card or sound, tested with made-up events: a break of A clears B and C.
3. First kinds: jump, drift, speed, near miss, distance. 4. Sign, panel, timer, reward, saving. 5. The other kinds, each with a script in `rebase/compare/plays`.

Finished when one dare of each kind says "won" and "lost" in the same second of the same drive in the original and in ours.


## Missions in the engine

`src/missions/` runs the game's own scripts, read from the player's copy, in a Lua 5.1 of their own beside the Luau of the mods (Luau cannot read the game's compiled scripts). Begun by masterpasta2009 (Lewis Vigus) in pull request 13, rewritten on 2027-01-01.

| File | For |
|---|---|
| `mod.rs` | what the game asks for: dares, steps, blows, results |
| `lua.rs`, `bridge.c`, `prefix.h` | the only unsafe code: every call into Lua is protected, no panic and no longjmp crosses the border |
| `scripts.rs`, `natives.rs`, `world.rs` | the packages, the engine's names in them, roads and rays |
| `host.lua`, `dares.lua`, `markers.lua` | the engine as the scripts see it |
| `markers.rs`, `../map/gates.rs`, `../hud/gates.rs` | the yellow gates |
| `../playing.rs` | the hooks in the game: menu, task, blows, money |

**A function of the engine that is not built stops the mission and is named.** `host.lua` lists which may be missing because they only show, play or record something. A dare with a condition that is not built is not offered: 17 of 80 are (`missions::tests::what_is_not_built_says_so` prints them).

- [ ] The same drive of dare 402 in the original and in ours: when it is won, when lost, which blow counts (ours: speed times mass against 4000)
- [ ] When the original takes a gate as passed; ours: over its line, within half of the road
- [ ] A dare pays once, also after a new start (`Progress::won`); the scripts themselves forget what was won, and the menu does not show it
- [ ] Nobody played a dare in the window yet, nor in traffic
- [ ] The game's panel for a dare, its screen of the result, the hint to try again
- [ ] Conditions for the other 63: overtakes, things smashed, near vehicles, camera, boost, other cars
- [ ] Missions: `RaceManager`, other drivers, cutscenes, spawning

To look at: `--shot x.png --dare 402 --gas 1`, `--shot x.png --course SpeedRoute --gate 1 --before 45`.
