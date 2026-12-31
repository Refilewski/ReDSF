# Missions, the story, everything to play

Historical planning notes below describe the earlier engine. The current runtime is documented in the Lua mission runtime section. Facts: ../missions.md.

Counted in the game's own scripts on 2026-12-28 (`gamelogic/progression/data`, `ScriptsCompetitive`, `ScriptsSplitScreen`):

| | In the original | In ReDSF |
|---|---|---|
| Story | 65 missions and tutorials in a prologue, 7 chapters, a finale and an epilogue | none; the script of the first one runs to its end alone, without the engine (`../missions.md`) |
| Challenges | 36: 12 races, 7 stunts, 5 time trials, 2 escapes, 2 drifts, 8 action (13 of them out of films, for the tokens) | none |
| Activities | 50: 12 takedowns, 10 races, 10 stunts, 9 checkpoints, 5 team races, 4 escapes | none |
| Dares | 80: 49 stunts, 31 of speed | none |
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
- [ ] **Red lights after the game** (read 2026-12-29, `../WORLD.md`, "Read in the program, not built yet"): every crossing with its own times, and queues that come off smoothly; ours has the same times everywhere. The times themselves are still to be read from the files
- [ ] Hints from xob0t's notes, **still not confirmed** after a second look: people look around 20 times a second and flee in one of eight directions (what runs every 50 ms is their animation, 0x576510)
- [ ] Cutscenes (the reader is there, `../film.md`; what is missing: the list in the film engine below, step 6), then the whole story
- [ ] With it: several saves and copies of them, difficulty, cars that are locked

## How dares could be built (proposed 2026-12-31, not agreed to)

For them: played in free driving, without scripts of missions, cutscenes or actors; the rules are read (`../missions.md`, "Dares and activities"); jump, drift, near miss and overtaking are counted already (`stunts.rs`), money, signs and saving exist (`goals.rs`, `progress.rs`); the list of 80 can come from the player's own copy (`media.rs` reads tables out of compiled scripts). Activities and challenges need the same chain of conditions. Against: players ask for the story first.

1. Read the 80 entries of `dareprogression.lua`; a test counts 49 stunts and 31 of speed, by chapter 1, 11, 12, 12, 12, 12, 12, 8.
2. The chain of conditions as a module of its own without card or sound, tested with made-up events: a break of A clears B and C.
3. First kinds: jump, drift, speed, near miss, distance. 4. Sign, panel, timer, reward, saving. 5. The other kinds, each with a script in `rebase/compare/plays`.

Finished when one dare of each kind says "won" and "lost" in the same second of the same drive in the original and in ours.


## Lua mission runtime

Use the Missions and challenges or Dares pages in the game menu. `ReDSF.exe --missions` resumes the story, `ReDSF.exe --mission "name"` starts a named card, and `ReDSF.exe --dare 301` starts a dare. `--list-missions` and `--list-dares` print available names and IDs. The engine reads the installed game's script packages and vehicle data in place. The Lua 5.1 mission VM runs separately from the Luau mod VM.

The bridge executes the original card, goal and progression scripts. It supplies the simulation clock, vehicle poses, driving inputs, damage, road queries, scripted vehicle movement and Shift transfers. Scripted vehicles participate in the scene and collisions. Target markers and objective text appear in the HUD. Original result callbacks drive retries and story advancement. Mission progress is saved to mission-progress.txt next to the program.

The headless audits discover cards and dares from the installed game data. The motion audit starts each of the 180 cards and drives for 10 simulated seconds with the map collision world attached. The dare audit starts each of the 80 dares and runs it for five simulated seconds. The three multiplayer tutorials use local training actors based on their route data. This does not provide online multiplayer.

Run the integration tests from `rebase/engine` with `DSF_GAME_DIR` set to the installed game directory. Use `cargo test --offline --lib missions::native::` for the regular tests. Run `cargo test --offline --lib missions::native::tests::audit_mission_startup -- --ignored --nocapture` for the full mission startup audit. Run `cargo test --offline --lib missions::native::collision_tests::audit_dare_startup -- --ignored --nocapture` for all dares. The ignored `audit_mission_motion` test also exercises simulated driving.

These audits do not establish completion of every objective. Cinematics, full presentation and network sessions require additional integration. Vehicle AI uses the local movement model. Full mission playthroughs and comparisons with the original remain necessary.
