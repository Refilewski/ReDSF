# Missions, the story, everything to play

Historical planning notes below describe the earlier engine. What is built: the last chapter. Facts: ../missions.md.

Counted in the game's own scripts on 2026-12-28 (`gamelogic/progression/data`, `ScriptsCompetitive`, `ScriptsSplitScreen`):

| | In the original | In ReDSF |
|---|---|---|
| Story | 65 missions and tutorials in a prologue, 7 chapters, a finale and an epilogue | none; the script of the first one runs to its end alone, without the engine (`../missions.md`) |
| Challenges | 36: 12 races, 7 stunts, 5 time trials, 2 escapes, 2 drifts, 8 action (13 of them out of films, for the tokens) | none |
| Activities | 50: 12 takedowns, 10 races, 10 stunts, 9 checkpoints, 5 team races, 4 escapes | none |
| Dares | 80: 49 stunts, 31 of speed | all 80, from their signs and the menu |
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

**A function of the engine that is not built stops the mission and is named.** `host.lua` lists which may be missing because they only show, play or record something. A dare with a condition that is not built is not offered: all 80 are in the game (79 in a test without the props of the city; `missions::tests::what_is_not_built_says_so` prints them).

- [ ] The same drive of dare 402 in the original and in ours: when it is won, when lost, which blow counts (ours: speed times mass against 4000)
- [~] The big yellow signs (the user, 2027-01-01: "te takie żółte marki na mapie duże beacony"). The game has three kinds; which one the user means is not confirmed:
  - [x] 2027-01-01. The yellow and black column into the sky at a place to go to (style "Hotspot": models 8 and, beyond 400 m, 173; 15 on the map). Drawn by the game's script; a place counts from 20 m. No mission that uses it runs yet, so it is only seen with `--beacon`. Missing: the dark disc on the street, its beat (Pulse), the sign at the edge of the picture
  - [x] 2027-01-01. Dares in the city (blue in the game: column 275, picture 271; `missions/places.rs`, `goals/dares.rs`): seen from 300 m, invites from 25 m, Focus begins it. All 80; a won one goes. The 300 m are the game's own (0x845C50); the fade there is a guess
  - [ ] The yellow signs over the cars of missions (`mfeedback.lua`, models 292 to 299, locked 83 and 85), and the signs of the 50 activities: not put up, because none of them can be played
- [ ] When the original takes a gate as passed; ours: over its line, within half of the road
- [x] 2027-01-01. A dare pays once, also after a new start (`Progress::won`); the menu writes "Won" beside it
- [ ] Nobody played a dare in the window yet, nor in traffic (begun from its sign with the key, without a window: 302)
- [x] 2027-01-01. **"Dobra rób dares do końca"** (the user): the game's panel (task, bar, clock), "press ... to retry dare" with the key, the screen of a won dare with its picture, colour and five seconds, OBJECTIVE in the place of HINT with the dare's own hint, the sounds. All of it from the page "Master" and the scripts (`hud/dare.rs`, `dares.lua`), compared by eye with pictures of dare 402 in the running game. Until the first dare is ever won a lost one begins again by itself, as in the game.
  Tests: `hud::dare`, `missions::tests` (a_lost_dare_asks..., without_an_answer..., before_the_first_win..., the_end_stands_five_seconds...), `compare/plays/dare_lost.play`, `dare_won.play`.
  Left: the speed of the running text is one unit for a picture of the page, taken as 60 a second and not measured. The sounds HUD_Online_Timer_10Seconds and _0Seconds are not in the game's package, so they are silent there too
- [x] 2027-01-01. Six willpower dares read the earnings of `Stunts`, independent of the purse. Four prop dares use only new hits reported by `Props::car_from`. 105 won and lost on a strip of bollards, 306 won from landings, 318 filtered by the lanes of real roads. No comparison with the running game.
- [x] 2027-01-01. The game now sees the current velocity in both its car and its script wrapper, and displayed speed uses the speedometer curve in m/s. First-person views, overtaking and near misses, active boost, handbrake, vehicle filters, bumps against different cars, jumps over traffic, rolls and driving against traffic use the physics, controls, AIEX lanes and the game's own scoring callbacks. Tests include 401 with 15 cars on a flat strip and 106 with repeated contacts. The exact pass geometry and lane transitions still need measurement.
- [x] Shift retains script identity when returning to the same car, including a car handed back to traffic. 112 and the four multi-car speed dares have tests for changing and reusing vehicles of the same model.
- [x] Actual wheel contact on the ramp truck deck starts a ride. Leaving it in flight checks both speeds separately. 303 won with three physics launches using separate cars on a test strip. Clearance and velocity thresholds still need a live comparison.
- [x] 2027-01-01. **"zrobi przyczepy holowanie i thrill cam"** (the user): the last 7 dares. Trailers to drive under (411, 417) and towing (205, 118): `../WORLD.md`, "Trailers and towing"; Thrill Cam (403, 405, 412): `cameras.md`. Tests `trailers_count_every_car_once`, `towing_needs_something_behind`, `thrill_cam_has_to_be_owned_and_on`: the scripts win and lose them, with made-up events. Without the Thrill Cam its three dares begin and say that it has to be bought, as in the game
  Left: nobody has driven one of the seven to its end, and 85 mph with a car on the hook is only known from a test on a flat plate
- [~] 2027-01-01. **"No to na co czekasz miałeś zrobić całe dates"** (the user): the rest of the dares. Built:
  - the panel between key and start with its own camera, buttons and fade (`goals/preview.rs`, `hud/preview.rs`), also in Shift; its tune; the line of the reward 2 s after a first win, the purse waits for it
  - what a dare needs ("perform this dare in a taxi", "buy Thrill Cam..."), said by the game's scripts in the middle and behind HINT (`dares.lua` `overhear`)
  - the dark disc on the road, 7.5 m, laid on the ground with 16 x 16 points (0x52AEF0), also under targets of missions (`map/hotspot.rs`); signs of dares now stand in Shift too
  - marked cars: a sign over the roof within 100 m, on the map within 300 m (0x75F9C0), four arrows beside a trailer within 150 m (0x75CEE0) (`missions/marked.rs`)
  - a towed car hits others, and the scripts are told (`Traffic::shocks`, `Blow::behind`). Blows of the towed one against walls are not built
  Ran: `cargo test --release --lib -- missions::tests` once (36 good, 3 failed), those 3 repaired and run alone, good; tests of disc, trailer and hud good; pictures of disc, Shift, taxis and trailer looked at.
  **The force of a hit** (2027-01-01, the original muted, saves copied before): the same wall with the same throttle gave 9,953 to 12,680 N·s there and 6,219 in ours, which left out `vehicle::BODY`. Now 10,776. Walls and cars go through the same function (0x4996D0), and the police and the money read the same number, so all of them changed. A hit ends dare 402 from 4,000 on.
  **Checked after the last edits:** `cargo test --release` 381 and 37 good, `try.py` 28 scripts good, `dev.py check` good. `test.py --changed`, before the force was changed: of 10 that failed crowd, telemetry, intro, window, scripts and safe options are good when run alone; **police, distances, legs (the driver of the Buggy, 293) and data (11 cars with another count of materials) still fail, cause not looked for**.
  **To do next:** 1. `shots.py`. 2. The original beside ours, muted: a hit with a car, 402 won and lost, speed of the text, angle and fade of the preview's camera, sign, disc and arrows. Winning there may write into the user's save: compare it with the copy.
  To look at: `--dare 402 --dare-pose 3 --frames 200` the panel (with fewer frames it is not there yet), `4` beside the sign, with `--shift 0` from Shift; `--traffic 250 --dare 411 --model 123 --ram 0.1` behind a trailer
- [ ] **"also give missions to codex", "i mean we want story mode and blue side missions"** (the user, 2027-01-01): Codex builds the story and the activities with the blue signs (read so by us, not confirmed), in `../ReDSF-codex-missions` after `../codex-story-brief.md`. Needs `RaceManager`, other drivers, cutscenes, spawning. Its patches are checked and merged here, one for each stage

To look at: `--shot x.png --dare 402 --gas 1`, with `--dare-pose 1` the question after a loss and with `--dare-pose 2` the end, `--shot x.png --course SpeedRoute --gate 1 --before 45`, the same with `--beacon` for the column of light.
