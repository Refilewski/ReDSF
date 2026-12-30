# To do

The one plan for ReDSF (the user, 2026-12-28). **What is still to be done stands only here**; what is there already, with how it was found out and how close it is, stands in `DONE.md`.

- `[ ]` to do, `[~]` begun. A finished point goes out of here and into `DONE.md`. What the original has is finished when a test against the running game says so (rule 10 of `../AGENTS.md`), not when somebody likes it.
- **Part 1 is everything of the real game that our engine does not have yet**, part 2 what is only ours, part 3 the project around it. Within a part work goes from the top; the user may move anything.
- **For every feature of the original (part 1): first look up its part in xob0t's DriverSFDecomp** (the user, 2026-12-29), not the whole of it at once. How: the skill `driver-sf`, chapter 4. Done so far: police, the player's skill, scratches; read by GPT: driving, camera, Shift, traffic, people (what was new stands in this plan); Shift, abilities, life of a mission, dares, activities, economy; upgrades; people of the story in cars, red lights, ways of people on foot, sound of places and the horn (`WORLD.md`, "Read in the program, not built yet"); open: faces with speech (nothing found)
- **Nothing is built that the original does not have** (the user, 2026-12-29: "Nie robimy niczego czego w oryginale nie ma"). New work comes from part 1; the points of part 2 rest until the user asks for one by name. What others have made and is good although it is not 1:1 becomes a switch under "Beyond the original", off by default (rule 13 of `../AGENTS.md`, 2026-12-30).
- New wishes go in at once, in the user's words, into the part they belong to.
- After every task: this file and `DONE.md` first, then the document of the subject.

| Part 1: from the real game | State |
|---|---|
| 1.1 Mistakes against the original | **first** |
| 1.2 Driving, damage, things on the street | nearly there |
| 1.3 Cameras | nearly there |
| 1.4 Shift | nearly there |
| 1.5 Traffic, people, police | rules there, the drivers' thinking ours |
| 1.6 Interface | instruments and Shift there, menus missing |
| 1.7 Money, garages, tokens | first version |
| 1.8 Sound | first version |
| 1.9 Picture | small rest |
| 1.10 Missions, the story, everything to play | **nothing in the engine yet** |
| 1.11 Split screen and online | nothing |
| 1.12 Not understood yet | |

# In progress

**To resume (2026-12-30):** the five test tools, the plate, the five bugs GPT was given, pull request 7, "Beyond the original", Shift past houses, the number of people and the jump off the metal ramp are in 0.1.6. The folders `../ReDSF-gpt12` to `gpt22` are finished with and may go to the Recycle Bin with the user's word. Next: the first open point of 1.1.

**Four small things** (2026-12-29, in 0.1.5): speed of the mouse in the menu, the map that fades in, the glass that bursts with its sound, the motors of the pad (`DONE.md`). Left of them: none compared with the running game, no pad was connected; in replays only the glass of the player's car bursts, not that of the traffic or of actors.

**The films of 0.1.3** (2026-12-29) are finished, the user has not judged the second TikTok one and has published nothing (`film.md`).

**To resume (2026-12-29, night):** the people of the cutscenes and the editor's page "Cars and people" are written and tested without a window (steps 4 to 6 of the film engine below), committed and pushed (6667440). GPT then read films, sounds, moods, effects and props of the scenes (`FORMATS.md`, "Cutscenes"). The Bink films lie over our picture with their sound since then (`film.md`), and the props stand in the scenes. The blending cameras and the ravens are in too; all of it is committed and pushed (b9008d1). GPT's tasks 7 to 9 are read and written down. Next: events of sound of the scenes, then effects and moods; scene 39 when the game runs anyway; or red lights after the game (1, "Red lights").

**To resume (2026-12-29):** the cameras of the cutscenes are measured beside the running game and repaired (`film.md`, "The game's cutscenes"). Cars of a scene in modes 1 to 3 drive by themselves like in the game (`engine/src/follow.rs`). **Next:** the people of the story (step 6 below: models and skeletons are found). GPT also read Shift and missions in xob0t's notes; the new points stand in 1.4 and with the missions. All of that is committed and pushed (91984a0), and so are the updater (8f07d05) and the guard against the crash (3ef1a44), released as 0.1.4.

Otherwise nothing half done. The new README and everything measured again went out with 0.1.2 r1 on 2026-12-28.

# Part 1: from the real game

## 1.1 Mistakes against the original

- [x] **Bug: the program crashed when switched to night** (GitHub issue 5, Radeon RX 6800S): the reporter wrote on 2026-12-30 that it works in 0.1.4 and 0.1.5. So the guard of 0.1.4 (a shader read data ahead) was enough. The issue was closed on 2026-12-30
- [~] **Bug: macOS, changing to full screen stops the program** (two reports in `#reports`, 0.1.3 on 2026-12-29, built by the player): PANIC in winit 0.30.13, `window_delegate.rs:1391`, from `set_fullscreen` (`win.rs`, `switch`). Likely repaired by naymapl (pull request 7, 2026-12-30): macOS lists modes that it refuses to set, only usable ones are offered now. Seen to work on their Mac, not tried here; ask the two reporters after the next release
- [ ] **Sign of a film token: what is left** (its second layer is built, 2026-12-30, `WORLD.md`, "Signs and panel"): the soft light around the clapper board, and what lies behind the sign is not bent, only the sign itself (that needs a copy of the finished picture); the drift of the waves by 0.045 is read from the material, only that of the specks is measured; whether it fades in the distance
- [ ] **Shift: what is left** (2026-12-30; the eye goes under decks now, `compare.md`, "Under decks"): at (-3043, -2529) the game's deck reaches about 5 m further than our boxes, so for a moment the eye is 2.9 m too high (which collision data is missing there?); the third look of 0x7B56C0, only for cars longer than 6 m, is not built; Shift from a car that stands far from every road (a park) and climbing down over a house were not measured
- [ ] **People: what is left of their number** (2026-12-30, the number itself is done, `WORLD.md`): at the two of 11 places without pavement near the game keeps 4 people, ours none; around which place people are kept in the Shift view was not measured (the game: 82.5 m ahead of the camera); how far away they are taken off is ours

## 1.2 Driving, damage, things on the street

- [ ] **The bar fills again from the moment the ram is let go** in the game (state 2, the throw; measured 2026-12-29 with `both.py`), ours waits until the throw is over: about 7 points less
- [ ] Found by `both.py drive`: ours is up to 2.6 km/h faster between 1.2 and 2 s of full throttle (three scripts, each time)
- [ ] `both.py chase`: 6 km/h apart at 3.2 s, and the game counts one of two police cars that were put behind the player: look why
- [~] **The plate for tests high above the map** works since 2026-12-30 in the original and in ours (`compare.md`, "The plate"). Left: only wheels stand on it, not the body of a car; other cars than the Challenger not tried
- [ ] `test.py` with all groups at once overloads the computer: "window", "telemetry", "safe options" and "scripts of mods" ran out of their time on 2026-12-30 (loading took 38 s instead of a few), one after another all four pass. Run the tests that open a window after the others
- [ ] **Bug: in a jump the car is thrown back and stands still** (the user, 2026-12-30; found by Timmy, `../ReDSF-timmy3/FINDINGS.md`, not checked by Claude): when no ground is found below for 0.25 s, `Vehicle::rescue` puts the car back to an older place with speed 0 (60 m back in a made-up gap). The street of the user is not known. Real falls out of the map must still be caught
- [ ] **The bar fills too late after a ram** (Timmy, the same file, from the game's scripts and our recordings): the game fills it from the release on, ours only after the throw (0.4 s, 7 points at level 3). A patch lies there: `ram-refill.patch`, not applied. The ram's own limit of speed for each car is missing too
- [ ] **Air drag and rolling resistance near the top speed** (Timmy read the drag at 0x8BE410; xob0t's `handling.md` says the same and adds rolling, 0x8BA760; not measured by us): the game multiplies both by the speed limiter (0x8BC4D0), so with full gas they fade from 90 % of the top speed on; ours (`vehicle.rs`) always work in full. Cars with p509 above 0 (Audi RS6, 255) are too slow there. The game's drag also grows on surface 0x38
- [ ] Found by `distances.py` (2026-12-30): around the end of the ram in `boost.play` ours is up to 55 km/h apart at 7.0 s (the game's own runs: 5). Look at that second first: a blow at another moment or the push of the ram
- [ ] `both.py`: the second run of a script starts with the damage of the first when the car stays the same (0.017 to 0.028 seen on 2026-12-30); repair the car at the start. Pressing against a car that stands was not tried in the original
- [ ] Found on the plate: braking to a stop and on into reverse, ours is 5.8 km/h faster at 23.4 s of `plate_straight` (the game's own runs: 0.5)

- [~] **The car sometimes bounces too hard; driving up the ramp truck and the jump off it differ from the game** (the user, 2026-12-28). Repaired with the game's own law of the blow, measured with `check jump`. **The jump off the metal ramp is 1:1 since 2026-12-30** (`compare.md`, "Off the metal ramp": a car is 1.73 times as heavy in a blow). Left: the jump off the ramp truck was **not measured again** with the heavier body (`check jump`; until then it flew 0.3-0.7 m too low at full speed); `compare.md`, the end
- [~] Walls, steering from keys and pad, friction and turning after a hit: read from the game and written on 2026-12-28 (not judged). Left: the game turns about 8°/s a beat along a wall, ours 5. The suspect `contact.corner` 0x894060 is nearly cleared (recorded with Frida on 2026-12-29 in two drives into walls: it changed the contact in 2 of 397 calls, so it is hardly the cause of the slower turning along a wall; contact.change itself changed 277 of 397). **The law of the blow is cleared too** (2026-12-30: 4748 recorded calls, all the same in ours), so the difference lies in what goes into it: place and number of the points, order within a beat, the change by `contact.change` 0x894600. Recording: `record.py play wall ...`; the end of a long slalom still points another way
  Next for the wall (`physics.md`, "Along a wall"): measure the points, order and number of blows a beat in ours on `wall.play`, then compare the same window. One try is ready, not tested: the game takes min(25 x depth, 1.5) m/s off the speed at the point, ours does not
- [ ] The rest of "Next: driving" in `compare.md`
- [ ] **The ramp truck 1:1** (the user, 2026-12-28: ours look odd; "lawety", so perhaps car transporters and tow trucks too: ask what exactly is odd, how it looks or how it drives and jumps). Now only model 298 has a deck, four points read from its mesh (`DECK` in `traffic.rs`). To do: the game's own collision shapes (polyhedra, material 22, `FORMATS.md`, "Collision shapes of cars"), whether the ramp moves, how it hangs and drives, the other trucks and trailers; then side by side in `compare/`
- [~] Damage: how much a blow does and which parts take it is the game's since 2026-12-28 (not judged). Left: scratches from scraping (0x8809F0; the rule is read since 2026-12-29: strength = 0.002 x (sliding speed)² x (damage of the blow + 0.1), nothing below 0.01, so with a light touch from 7 m/s on; not in the engine), the wing on the side of the hit (`WORLD.md`), the game's own springs and stops of bonnets, boots, doors and bumpers (ours are made up), dents beside the real game, the wheel after damage
- [ ] Props: a puddle round the hydrant, flying with the game's own weights (known since 2026-12-29, `FORMATS.md`), sounds of the missing materials

- [ ] `check kerb` got worse since the numbers saved at 18:01 on 2026-12-28 (it still passes): in the city 1 rocking instead of 0, largest swing 6.3 mm instead of 1.2. Find which change did it (44bfc6a or f322bee)

## 1.3 Cameras

- [~] **Cameras of the car as a test against the game** (2026-12-28, `python rebase/compare/pair.py cameras`, `again` = without the game; numbers in `compare.md`). All tests have run since (2026-12-28), and measuring again gave the same numbers. **Next step**: what is left while looking around: the bumper looking back 15 cm, the chase camera looking back during a crash up to 53 cm
- [~] All cameras of the game 1:1 (details below); chase, bonnet, bumper, driver's eyes, looking back, ram and boost written
- [ ] **Cinema camera** (the user, 2026-12-28): while driving, a camera that changes by itself from shot to shot. Not there yet: only films have such shots (`film.rs`, `studio.rs`; they can be used for it). Read 2026-12-29: the replay has a camera with 12 modes (0x73CE90), of which 2 to 5 are the cameras of the car; one that changes by itself while driving was not found, but not all of the camera code was searched
- [ ] Hands on the wheel in the driver's eyes and the instruments in the cabin (the mirror of the bonnet camera: look up first whether the original has one)

## 1.4 Shift

- [~] **Shift, boost and ram compared with the game at the same places, as tests** (the user, 2026-12-28): look, animations, the interface and speed 1:1 ("it is to look the same"). Boost and ram done as drives of `compare/` (2026-12-28; the boost was too strong, repaired). **The camera of Shift is a test since 2026-12-28** (`python rebase/compare/pair.py shift`): eye 0.4-2.3 m apart on average (measured again the same evening, `compare.md`). **At street height it is not 1:1**: pushing the stick sideways leaves the direction 8 deg off for good, and after turning the eye stands 4 m from the game's (21 m behind the middle instead of 25), the same twice; look for an obstacle that only ours keeps clear of, and for the turning on a sideways push. Left: signs, time and choosing cars as tests, the way home along the streets (`doZapReturn` from far away flies low along the streets, ours in an arc over the houses), the way into a car; **`check.exe shift` failed in its last run**: 1 of the flights, 3 moments without ground at [-2392.1, 66.5, 1754.2], where the collision data end (`known` false), to repair or not to count; and the look of the bar and the camera during boost and ram as pictures
  - [ ] Zones where Shift is not possible (found by GPT after xob0t's notes, read in our database 2026-12-29: 0x7B1090): when a zone is on, no car inside a sphere (all three coordinates) can be taken. Ours knows none. Only the multiplayer mode Rush Down makes such a zone in the scripts (GPT 2026-12-29), so this can wait
  - [ ] What else a car needs to be taken (0x7C3390, 0x8CF0D0; GPT 2026-12-29 in our database, not measured): damage below 1, not of kind 6, not on the list of forbidden cars, and on the list of allowed ones when a mission limits them. 0x4936D0 only asks whether another player has the car, and the part 0x52 never says no offline (GPT 2026-12-29), so in free driving nothing is missing there. The lowest height and the speed of the flight are blended between two levels (0x7BC0A0, 0x7BC110)
  - [ ] Abilities by the scripts (`abilityconstants.lua`, `scoresystemability.lua`; GPT 2026-12-29, compare with ours): boost needs 10 to begin and takes 60 a second, with upgrades 38, 32, 28; ram costs 20 and 8 a second while held; upgrades raise only what is gained (1.2, 1.4, 1.6)
  - [ ] Still different from the game in Shift: the sign over the own car stands too high; no signs of activities, dares and challenges on the maps (ask the user: only when they can be played?); the sea from high up; the camera at the street behind obstacles. Not looked at yet: the car on the card for cars of the traffic, in Modern and at night
  - [ ] Shift, the rest: ZOOM IN/OUT with the player's own key (`zap_controls_*`), the map on the way up and down (`minimap_to_zap_*`), the triangle on the ground (`iZapTriangle`)
- [ ] Shift: the squares of the sea in Original from the top height (three kinds of water of different brightness meet in straight lines; on the user's picture `shift-farest.png` the game shows none)
- [ ] Shift: the trail of light on the own car; the steep street sutro_8l_north_01 tried again

## 1.5 Traffic, people, police

- [~] **Traffic 1:1** (the user, 2026-12-28: cars did not brake for the player and stayed standing after a hit). Written, not judged: as many cars as in the game, its models for each road, braking for a player who cuts in or crosses, cars that were hit drive on. Left: rare cars by the 17 regions (0x7EB970), how the game's drivers follow, brake and plan (`WORLD.md`; Astra's report must be checked further), how close to the edge of a car the game's drivers pass
- [ ] Ways over crossings by the game's own links between lanes (found by Astra, checked 2026-12-28: `FORMATS.md`, "How a lane leads on"); ours choose by the ends of roads
- [ ] The jump aside of people measured in the running game: when, how far, when they shout
- [ ] **Police by the game's own rules** (read in the program 2026-12-29, `WORLD.md`, "How the game does it"; ours differs): caught after 3 + 10 s and not 10; escaping counts only 10 s after the start; new cars only in the first 120 s, faster when more are missing, a patrol car close by first; ours sends one at once when the player's car is half broken, the game does not; 5 patrol cars 250 m apart, ours 2; the player's skill and its cube; the three tactics. Then a test beside the game
- [ ] Police: barricades, helicopter, voices, felony that grows, speeding; what being caught costs
- [ ] The rest of the game's animations: people who turn round and take fright at a horn; feet on slopes; Tanner steering hand over hand and looking back in reverse, blows from the side, passengers; birds; sitting people

## 1.6 Interface

- [~] **The interface 1:1 with the game, its animations too** (the user, 2026-12-28: "Dokładny obraz to ui 1:1 z animacjami i wszystkim takim samym", the exact picture is the UI 1:1 with animations and everything the same). Read from the game's files, not drawn again by hand; this replaces our own drawings of instruments, maps, Shift and menus
  How: `FORMATS.md`, "Interface"; reader and pattern `rebase/ui/`, player `rebase/engine/src/scenes.rs`. In this order:
  - [ ] Money, tokens, challenges, LOSE THE COPS (`mission_*`, `dare_*`, `prompt_*`)
  - [ ] The pause menu and the main menu (`Pause`/`PauseMenu`, `Main`/`Main Menu`) **only in Original and Console. Modern keeps our new menu, the user likes it** (2026-12-28: "A Nowy Styl menu pauzy zostaw do modern tbh podoba mi się")
  - [ ] Left out by the reader: objects with a camera of their own (3D), tracks that change a picture or a text (1785), colours of single corners (channels 140-171), the grain over the menus
- [ ] Signs of activities, challenges and dares in Shift and on the map: blue to do, white done. Their 166 places are in the game's scripts (`progression/data/`). Only when they can be played
- [ ] The full map in the pause menu with legend and filters (`map.png`, `pause-map.png`), dirt roads brown on the maps, the slanted panel with the points of a chase (`boost.png`), the garage's shop with upgrades (`garage-*.png`), statistics, the look of the menus
- [ ] The rest of the game's interface
- [ ] The flashes of the minimap's frame: 1.10

## 1.7 Money, garages, tokens

- [ ] Garages pay for the share of cars owned too, more with the upgrade, and not during chases (read 2026-12-29: `WORLD.md`, "What the garages pay in the game"); ours pays 100 a minute for each and nothing else
- [ ] Garages: their upgrades; tokens: the challenges behind them (their titles are shown since 2026-12-29)
- [ ] Buying the two upgrades of the boost and the ram (size and refill, three levels each; the numbers are in the game's scripts and work already, chosen in the menu)
- [ ] Money for driving measured in the running game: limits and sums (read from the program until now); under a trailer is missing

## 1.8 Sound

- [ ] Reverb, tunnels, the game's model of wind
- [ ] Boot (Enter)
- [ ] Sirens, what is left (`WORLD.md`, "Horn and siren"): streaks of light around lit lamps, lamps that turn on their hinge (0x87B920), a patrol car taken over during its chase, does traffic make way
- [ ] `both.py` (`compare.md`, "One script in both"), what is left: traffic that repeats, the mood and a pursuit in a kept situation, `horn` told by the original, `fly` tried, names of the sounds
- [~] **Tests of the game's logic without graphics** (the user, 2026-12-29): `python rebase/try.py` works (`engine.md`, "Tests"). To do: scripts for the rest of what was measured in the original: police chase, ram and boost, garages, tokens, the traffic; recordings of drives as wishes; an `end` of each script that also says what was heard (`Sound` stays off there)
- [ ] Loops for idling of the 19 cars made of grains, the general ambience by the game's own places (`WORLD.md`, "Sound and music"; both are said there to be missing or guessed)

## 1.9 Picture

- [ ] Smoke of the tyres ends in a hard straight line in Original and Console (repaired in Modern)
- [ ] What is left in Original: leaves, edges (the game uses MLAA, ours FXAA), far wires and billboards, the driver's hands (`compare.md`, "State")
- [ ] The game's shaders for blur by depth and by speed: when are they used? The `_NV` moods: when?

## 1.10 Missions, the story, everything to play

Counted in the game's own scripts on 2026-12-28 (`gamelogic/progression/data`, `ScriptsCompetitive`, `ScriptsSplitScreen`):

| | In the original | In ReDSF |
|---|---|---|
| Story | 65 missions and tutorials in a prologue, 7 chapters, a finale and an epilogue | none; the script of the first one runs to its end alone, without the engine (`missions.md`) |
| Challenges | 36: 12 races, 7 stunts, 5 time trials, 2 escapes, 2 drifts, 8 action (13 of them out of films, for the tokens) | none |
| Activities | 50: 12 takedowns, 10 races, 10 stunts, 9 checkpoints, 5 team races, 4 escapes | none |
| Dares | 80: 49 stunts, 31 of speed | none |
| Film tokens | 130 | all 130, they only pay money |
| Garages | 10 | all 10, without upgrades |
| Moods | 19 | all 19; outside the story only by hand |

- [ ] An engine for the original missions (`rebase/missions/`; mission 1 runs to its end on stand-ins)
- [ ] Mission 2 runs to 127.5 s and stops at `world.lua:311`, a radius that is missing (`missions.md`)
- [ ] Which version of a script the game loads when two packages hold different ones (13 of 92 paths, among them both first missions): look in the running game when a mission starts (`LUA-REVIEW.md`)
- [ ] The order that costs least: dares (80, in free driving, small goals), then activities, challenges, the story. **How the game judges every kind of dare and pays activities was read on 2026-12-29** (`missions.md`, "Dares and activities"; the list of all 80 with their conditions and numbers comes out of `dareprogression.lua`, 2026-12-30): ready to be built, a chain of conditions fed by a table, first those that ours can count already (jump, drift, speed, near misses, distance)
- [ ] The flashes of the minimap's frame (`minimap_flash_*`): in the game's scripts only the mission "Exposition takedown the getaway" (`iMinimap_flash` 2) and, for 4 s, the start of a chapter before Takedown is unlocked (4, until the map is unfolded) switch them on; an ordinary chase does not
- [ ] A car's own limit of damage (0x8D11C0, read 2026-12-29): with a bit set it is never damaged beyond its own number, so a mission can keep it from being wrecked. Ours has always 1 (`damage.rs`)
- [ ] What the first simple mission needs from the engine (GPT 2026-12-29, from the game's scripts): players, cars and places that stay valid, a clock, a queue of callbacks; tasks begin in group 1 and report single goals and their end apart, with the condition that ended them; a failed task alone does not end the mission; the callback of the result runs even when no result is shown. First test: the garage tutorial (`tutorialgarage.lua`)
- [ ] Doors of abandoned cars (0x77ADA0 by 0x77FD60, confirmed in our database 2026-12-29): when the car appears, front left and front right each open fully with a chance of 40 %
- [ ] **Red lights after the game** (read 2026-12-29, `WORLD.md`, "Read in the program, not built yet"): every crossing with its own times, and queues that come off smoothly; ours has the same times everywhere. The times themselves are still to be read from the files
- [ ] Hints from xob0t's notes, **still not confirmed** after a second look: people look around 20 times a second and flee in one of eight directions (what runs every 50 ms is their animation, 0x576510)
- [ ] Cutscenes (the reader is there, `film.md`; what is missing: the list in the film engine below, step 6), then the whole story
- [ ] With it: several saves and copies of them, difficulty, cars that are locked

## 1.11 Split screen and online

- [ ] Online, 11 modes with their scripts: Tag, Trail Blazer, Takedown, Tug of War, Checkpoint Rush, Rush Down, Burning Rubber, Pure Race, Sprint Race, Circuit Race, Team Circuit Race; ranks, upgrades and unlocked cars
- [ ] Split screen: free drive, showdown, survival, clean the streets, go the distance, and five of the modes above
- [ ] Only after missions and traffic; the list is in the table of LARecomp below

## 1.12 Not understood yet

- [ ] Tools for the game's code: `code.md`, "Next"
- [ ] **Better tools for finding out** (proposed by the AI on 2026-12-29; the user the same evening: all five, and the game as fast as it goes). **The pace is done** (`compare.md`, "One script in both"), **all five tools are written since 2026-12-30** (`code.md`, "Recording calls"; `compare.md`, "One script in both"). Left:
  1. [x] **Recorder of functions**: `record.py` (`code.md`, "Recording calls"), `contact.solve` is the same in ours. Next cases: `contact.change`, `car.engine`, the tyre
  2. [~] **Recorder of the scripts' calls**: `tape.py` works in the running game (`code.md`). Left: tape a dare and mission 1, then ask our side for the same (1.10: 243 of 323 functions are empty stand-ins)
  3. [x] **State with proof in `names.txt`**: `proof.py` (`code.md`). Only `contact.solve` is "tested" so far, all others count as read: give a state to what is recorded next
  4. [x] **Who writes this field, live**: `writers` of `dsf-code`
  5. [x] **One table of distances**: `distances.py`
  6. [~] The same drive differs in the original itself: `record.py apart` shows it from the first beat on, because the car that waits on throttle and both brakes trembles on its wheels, each time a little differently (turning up to 0.02 rad/s). On the plate four of five drives end within 0.3 m of each other, one 4 m away. Left: a start that is the same each time
  7. [ ] Several originals at once (the user's question, 2026-12-29): not tried. The pipe of the bridge has one fixed name, `game.py` takes the newest process and closes all of them, the saves are shared, and Ubisoft Connect may refuse a second one. No lock against a second start was found under the words "mutex" and "already running". The makers of driversf-forza run two virtual machines instead (`others.py read driversf-forza research/in-game-tests.md`). With one game at 50-150 times real time the gain is small: the start and the loading are what is left
- [ ] **A small local model as a helper** (the user, 2026-12-28: "instalujemy"): it names functions of `Driver.exe`, Claude checks only those that a task needs. Looked up on 2026-12-28: first try **Qwen4-35B-A3B** (Apache 2.0) in a version of about 3 bits, 16 to 23 GB, with llama.cpp through Vulkan, a part of it in RAM (about 100 tokens a second on an RX 9070 XT; the usual 37 GB version is too large here); second gpt-oss-20b (14 GB, just fits on the card). Ollama does not list the RX 9070 for Windows. Nobody has tested either on code from Ghidra. **Not downloaded: ask first, with the exact file.** Order: a trial on functions whose names are in `names.txt`, hidden from it; only when it is wrong no more often than the Haiku agents (about one in five), the 10 000 or so middle and large functions that belong to known objects, in small batches with pauses, because full load on the card once upset the driver. It only reads; answers go into a separate file like `rebase/code/guesses.txt`, all of them unchecked, also those it calls sure

# Part 2: only ours

## 2.1 Reported and seen

- [~] **Linux: the loading screen is coarse** (the user, 2026-12-29, a laptop with an Intel HD Graphics 630). Likely cause, read in the code: its picture was made once, at the size the window had before it was shown, and then stretched. Since 2026-12-29 `Splash` in `menu.rs` follows the size of the window; not seen on Linux yet: try the next build on that laptop

- [ ] Shift in Modern by day and in the afternoon: sunny walls burn out white from above; at sunset it is right (2026-12-28, seen while filming)
- [~] **Repairs on top of 0.1.6** (naymapl, 2026-12-30, a pull request): the free mouse outlives the menu; people who make way for each other do not tremble (steps to and fro 1.40 to 0.16 of 100, `check crowd`; still there: some on the links around corners); knocked cars come out of each other (`traffic.rs` `knock`, they stood up to 1.6 m deep); "Natural car paint" (`PICTURE.md`); on macOS the log says how many pictures stood too long and where (`metal.m` `mt_stood`); even steps of the game in a drift (`pace.rs`, `SYSTEMS.md`, "In a drift"; naymapl after driving, 2026-12-30: "definitely better"). Not measured beside the game: how people make way for each other
- [ ] **Frames in between on macOS (MetalFX), what is left** (naymapl's Mac, 2026-12-29): people beside the car in a tight bend; a thin seam where the road was off the screen in one of the pictures. Numbers: `docs/SYSTEMS.md`, "Metal (macOS)". In a window beside the screen the beat is measured (2026-12-29); full screen with a real mouse is not. The card has no room left at 1440p and 77 %.

## 2.2 Small things everybody sees

- [ ] Very wide screens (21:9, 32:9) and where the instruments stand on them
- [ ] Own music from a folder (MP3, FLAC, OGG)
- [ ] Distance, height and angle of the cameras in the menu
- [ ] The whole menu tried on a television; colour of the interface
- [ ] Mods (tools: `SDK.md`): an order chosen by the user, sounds, models
- [ ] **Script for sharper makers' badges** (naymapl writes it, 2026-12-28): makes `badges.png` from the player's own game files at the installation or the first start; the file itself never goes into the repository (rule 11 of `../AGENTS.md`)
- [ ] A mirror that shows what is behind, if the original has none (1.3)

## 2.3 Picture

- [ ] Picture: glow of the city at night, signs that light the street more (hardly seen now), drops on glass, denser trees, waves from the car, light patterns under water
- [ ] Picture: `PICTURE.md`, "Still missing", then `GRAPHICS.md`. Original and Console stay as they are
- [ ] XeSS, NVIDIA Reflex, DLSS frame generation, FSR without Direct3D 12 for Linux

## 2.4 Cars of one's own, Forza, Blender

- [~] Cars of other games as mods (the user, 2026-12-29: one importer, a repository of its own, `../uni-ReDSF` beside this one): the engine reads one format (`carfile.rs`, `MODS.md`), and makes the handling out of the car's real numbers (`handling.rs`). Tried on real cars and seen in the engine: Assetto Corsa, Forza Horizon 2, BeamNG.drive, Grand Theft Auto V (Legacy, Enhanced, FiveM), `.obj`. Its README has the table. Left:
  - a real car of a newer Forza (Horizon 3 to 6, Motorsport 5 to 8, unpacked) and of Forza Horizon 1 or Motorsport 4: written, no copy here
  - getting away from a standstill: 13 % off in the middle, no better than the nearest car as it is
  - front lamps that glow, dents, the page in the menu, two-tone paint of BeamNG, Need for Speed
  - a window for it: not now (the user, 2026-12-29)
- [ ] **A bigger Mod SDK: everything the engine can do can be changed by a mod** (the user, 2026-12-29). Today a mod is data only (`MODS.md`, `SDK.md`). In stages, each useful alone:
  1. a list of what the engine can do and which of it a mod reaches today; then the missing ones as data: weather, hours and moods, looks and quality, cameras, traffic, people and police, damage, boost, ram, Shift, sounds and music, interface, places in the city, scenes for films ("The film engine", step 5)
  2. [x] scripts for behaviour: written and tested 2026-12-29 in Lua and Rust (`SDK.md`, "Scripts"), not judged. Left:
     - C and C++: the example was never compiled; needs the wasi-sdk or clang, ask the user before the download. C#: not tried, may be too large for the room
     - what scripts do not reach: goals and marks on the map, small challenges of their own, menus, single people, where other cars and the police drive to, sounds and models of their own, an own order of the mods
  3. a described interface with a version number, examples, `--mod` commands that check a mod, messages that name the file and the line; two mods that change the same thing are named
- [~] **Protection against harmful mods** (the user, 2026-12-29): written and tested, `MODS.md`, "Protection". Left:
  - when the program unpacks zips one day: names inside it and what it unpacks to
  - the page Mods with a refused mod looked at by eye; Linux and macOS
- [ ] A garage with names and order: plate, height, camber, tyres, colour of the lights, stickers, saving a look as a file
- [ ] Textures made in Blender for Modern (details below; the user: "later")

# Part 3: the project

- [x] **Release 0.1.6** published on 2026-12-30 as the latest, all four systems, from 6182c03 (run 52767021789; Windows x64 built here): people, blows, ramps, Shift, "Beyond the original". Not tried on Linux, ARM64 or an NVIDIA card. Not announced in `#announcements`
- [x] **Release 0.1.5** published on 2026-12-29 as the latest, all four systems (run 52618064364 from bd6740a; Windows x64 built here from the commit after it, which only changes the build script and documents): horn and sirens, hints, glass, people, props and films in cutscenes, scripts of mods. `rust shift` still fails, `kerb` is still worse than its saved numbers
- [x] **Release 0.1.4** published on 2026-12-29 as the latest, from ce81a0e, all four systems (run 52554117850): updater, guard against the crash at night (not proven), film engine. `rust shift` still fails, named in the notes. The shaders are no longer compiled on a Mac but on Windows with the Vulkan SDK (the user). The README has players first, developers below (the user). Not announced in `#announcements`
- [x] **Release 0.1.3** published on 2026-12-29 as the latest, from 49c8509, all four systems (run 52489872222): pull request 4 written anew, cars of mods, repair for GeForce (not proven). `rust shift` still fails, named in the notes. Not announced in `#announcements`
- [x] **Release 0.1.2 r1** published on 2026-12-28 as the latest, from 6c5f6f5, all four systems (run 52395658433), notes with what does not work, `rust shift` failing named in them. Not announced in `#announcements`
- [x] **Two posts for Reddit** (the user, 2026-12-29): drafts `reddit-reverse-engineering.md` and `reddit-mod-sdk.md`; done by the user (said on 2026-12-29)
- [ ] **The film engine: cinematics at the most the engine and this computer can do, the game's cutscenes made anew** (the user, 2026-12-29). Everything of the game usable in films, an SDK for it, optimised, looking like cinema, perfectly fluid. In this order, each a task of its own:
  1. the recorder: the point below, measured
  2. [~] a quality "Film" above Max, for recordings only: written 2026-12-29 (`quality=film`, `samples`, `shutter`, 10 bits, ProRes; numbers in `film.md`), not judged. Left: night, rain and streets looked at; two styles in 10 bits; a choice in the film editor; adding up on the card instead of the processor, which now takes 23 ms a picture at 1080p and 90 at 4K beside the drawing
  3. [~] the camera of a film: written 2026-12-29 (`film.md`, "The film camera"): lens, aperture, a focus that moves, rails, crane, hand-held, three places on the car, leaning, dolly zoom. Not judged. Left: the same in scenes (`--play`), night and rain looked at, upright pictures, the new rows of the editor tried by hand, a list of focus points in the editor (now only in the file)
  4. [~] actors: written 2026-12-29 (`film.md`, "Actors"): other cars with drives of their own, parked cars, people with the game's animations, doors, lamps, sirens, on a line of time. Not judged. Since the same night all of it can be chosen in the editor (`film.md`, "Cars and people"). Left: Shift, boost and ram on that line (now only in scenes, `--play`), blows and dents put on a car by hand (now only as driven), the driver getting in and out, Tanner and the people of the story on foot as actors (they can be loaded now, `people::story`, but the clips of the street do not fit their skeleton), people who find their way round walls
  5. [~] the SDK: written 2026-12-29 (`SDK.md`, "A film"; `film.md`, "A scene in one file"): a scene as one text file that makes its own drives, places beside the car, `mod.bat film`, four examples, the same through `dsf-film`. Not judged. The editor shows cues on its line of time and opens the game's cutscenes. Left: scenes of the game played after a script (`.play`) in the same file, films inside a mod, keeping remarks when the editor saves
  6. [~] a cutscene made anew: written 2026-12-29 (`film.md`, "The game's cutscenes"; `FORMATS.md`, "Cutscenes"). It turned out that the game's cutscenes are scenes with cameras and cars after all, and the Bink films only lie over them: our engine plays all 88 from the player's own files. Not judged. The cameras are measured beside the game (`compare/scenes.py`, 11 scenes). Cars that drive by themselves do so since 2026-12-29 (`follow.rs`). The people of the story and of the street are in it, in cars and on foot, with the animations of the scene (2026-12-29). The Bink films lie over them since the same day. The films themselves may only be enlarged on the player's computer from their own copy (rule 11). **Everything that is missing or wrong** (list of 2026-12-29, night), in this order:
     - [ ] Props (written 2026-12-29, `DONE.md`), left: do cars of the scene bump into them in the game; track 38 of scene 80
     - [ ] **Next: sounds of the scenes**: 158 events, 44 commentaries in 27 scenes. Only the sound of the Bink films plays. The events have no place of their own, one shared source (`FORMATS.md`); the music pauses meanwhile; whether the city gets quieter has to be measured in the running game; the bank of a commentary is not found yet (follow 0x731000 and 0x730FA0)
     - [ ] Moods: 78 tracks in 59 scenes. How several are mixed and that a scene's comes before those of places is known (`FORMATS.md`); not known: which calls give the ordinary mood of the city
     - [ ] Effects: 130 in 14 scenes. The groups are `SFXV` in `media/SfxParticles.fchunk`; how long one lasts is known since 2026-12-29 (`FORMATS.md`, "Kind 19"), so they can be built
     - [ ] People on foot without a clip: the street stands with our own pause, the story in the first or last pose of its clip. In the game the graphs `PedsMale` and `PedsFemale` go on (states with several clips and values, not read), and for the story it names `Vehicle Default`, which is not in the file: look at scenes 11 and 63 in the running game
     - [ ] Wrong: scene 39 from 4.7 s, the game's truck stops and ours drives on. Why is open, to be measured in the running game (`film.md`)
     - [ ] Scene 87: one arrested man (`convict_02`, row 41, not among the 40 figures we load)
     - [ ] Blows and dents of the cars in a scene
     - [ ] The editor shows the Bink film without its sound; the switch for the films was never tried in the window
     - [ ] Not measured beside the running game: the films (colours, whether the game's effects lie over them, what is seen after the end of a short one in scenes 12, 19, 21, 37 and 76, how loud the city is meanwhile), the people, and the cameras of the other 77 scenes. In scene 27 a dark back of a head fills the middle of our picture: whether the game shows it so is not known
     - [ ] Too dark to see anybody inside the car: scenes 2, 25 and 35
     - [ ] Playing the cutscenes inside the game, not only in films and the editor (with the story)
     - [ ] Faces come last
- [ ] **Recording films better and faster in the engine** (the user, 2026-12-29). Measured 2026-12-29 (`film.md`): fetching the picture from the card was the slow part and is repaired, films are ready in less than half the time. Left, in this order:
  - [~] written 2026-12-29 (`Blend` in `studio.rs`), its test passes, recorded and looked at the same day (2 s upright: the old program 12 s, the new one with `blend 2` 10 s, `quality=best` 13 s; one run each): `fps 120` with `blend 2` in `.film` and `.play` gives a film of 60, weights 1 2 1, never over a cut. Left: `--finish` of `showcase.py` over to it. Why: the engine draws N pictures for each one of the film and averages them in linear light. Today 120 are recorded and ffmpeg blends them (`showcase.py --finish`): one lossy encoding more, a big file, and scenes of `--play` are left out of it
  - [~] written 2026-12-29, gained little, because the time went into fetching the picture from the card: drawing and encoding side by side (a thread of its own, three pictures wait at most). Before it `Writer::put` waited for ffmpeg in the thread that draws. A thread with a short queue of pictures
  - the card's encoder (AMF, NVENC, Quick Sync): not worth it at 1080p, the drawing hardly waits for x264 (0.3 ms a picture at most). Measure again at 4K
  - two styles over each other: each is encoded into a file of its own and decoded again; draw both and put them together at once, if the memory of the card allows it
  - `--play`: many scenes in one run, so that the city is loaded once
- [x] **A film with the new things, recorded, cut and put on YouTube** (the user, 2026-12-28): `ReDSF-news-2.mp4` (71 s, plan `rebase/film/plans/news.py`), text in `engine/films/ReDSF-news-youtube.txt`. Done by the user (said on 2026-12-29); the link is not written down here. The songs of the films after it: `film.md`
- [~] **Anonymous telemetry to Discord after a yes on the first screen, and crash logs** (the user, 2026-12-28). Written, tested and on (`#reports`, worker `redsf-reports`), not judged. In the hands of players since 0.1.2 r1, `faq.md` says what is sent. How: `telemetry.md`
- [~] **A Discord server for ReDSF** (the user, 2026-12-28). Made: roles, channels, tags, the first batch of findings and the list of missing pictures of the interface (`discord.md`, `tools/redsf_bot.py`). The bot's MCP is `@discord-mcp/cli` 0.34.1 in `C:\discord-mcp` (the user: it stays there, never delete it). Also there: example posts, 56 pictures of the interface, the icon, `#donate`, the welcome screen, the onboarding, the news channels (the user switched "Community" on). The welcome and the rules are posted, the invite stands in `../README.md`, `#faq` comes from `faq.md`, `#download` from the latest release. Left: the user puts the invite under the film on YouTube. Later: GitHub's releases into `#updates`, the forums joined with a ReDSF website as on FH2Mods
- [~] **Pull requests 1, 2 and 3 of naymapl** (read, added and closed on 2026-12-28; not merged, the user's word): Metal on macOS, keys that can be changed in the menu, seven languages, sharp logo, sound of 19 cars, horns, voices, breaking things, money for driving, sparks, shadows without rays, people who keep out of walls. Checked here on Windows: the 17 pictures are the same as before, tests as before. Changed by us: things on the street take no speed either (measured). **To measure in the running game (1:1), read from the program or made up until now:** money for driving (limits and sums), the jump aside of people and when they shout, how often they scold, how many sparks and bits fly, loudness of horns and of the cars made of grains, the paint each car begins with, shelters, phone boxes and hydrants in `compare/things.py`. Not a thing of the original: the window begins 40 m further down the street. To decide by the user: a package for macOS (needs macOS 26, unsigned)
- [ ] **GeForce crash: ask the reporter in `#bugs` to try a build with the repair of 2026-12-29** (`SYSTEMS.md`, "GeForce"); likely cause repaired, not proven
- [~] **Pull request 4 of naymapl** (2026-12-29; not merged, the user: "ma być 1:1 jak z grą potem przepisujemy po swojemu i creditujemy"): the signs and the panel of film tokens, what things throw, hints in the player's language. Checked against the files and the program, then written anew. Other than in the pull request: bits cover instead of shining, how hard a blow is by the program's own sum, signs seen from 300 m, the right title for each ten tokens, the panel's own words. Closed on 2026-12-29 without a merge and without a comment (the author had asked for an ordinary merge; the user: no). **To measure in the running game:** at which speed a bin and a phone box throw what, the panel beside ours
- [ ] **Not known whether the original does it, so neither 1:1 nor "Beyond the original" yet:** a hydrant's water lifts the car (11 500 N, ours); a driver who waits behind the player always sounds his horn. The game has a rule near the second one (reason 2 of 0x5422F0, 70 %, asked by 0x54FBD0): read who sets its flag, or measure both
- [~] **Pull request 7 of naymapl** (2026-12-30, closed without a merge and without a comment, as the user wants it): taken: full screen and frames in between on macOS, `pace.rs` (macOS only), clouds in blocks and the switch Finer clouds, signs of tokens covered by what is nearer. Left out: the mouse up and down and its new smoothing, because the running original does not do that (`CONTROLS.md`); since 2026-12-30 a switch under "Beyond the original". Nothing of macOS can be tried here. The code is not pushed yet
- [ ] HINT: shining also in missions and dares when they exist, its way out (`focus_outro`); it should shine when the instruments come back after the camera of the chase
- [ ] An escape from the police pays willpower, more the quicker it is (`felony_feedback.lua`: 1000 to 13000 by chapter, sinking to 250 to 6500): the hint promises it, ours pays nothing. All numbers: `WORLD.md`, "What an escape pays"
- [ ] Testers with more GeForces (RTX 4080 runs), newer Intel cards (HD 630 runs on Linux), a Steam Deck, ARM64, a wheel, a Hall keyboard, an Xbox pad and a DualSense (`SYSTEMS.md`, `CONTROLS.md`)
- [~] **A program that updates itself** (the user, 2026-12-29). Written and tested without the internet: `engine.md`, "New versions". Works with the real release 0.1.4. Left: Linux, a signature of our own, what is new shown in the menu
- [ ] **A package for Arch Linux** (the user, 2026-12-29: "sudo pacman"): a `PKGBUILD` that takes the release from GitHub. `makepkg -si` or `sudo pacman -U redsf-*.pkg.tar.zst` work with it at once; `sudo pacman -S redsf` only with a repository of our own that the player adds to `pacman.conf` (signed), and the AUR needs a helper such as `yay`. The program has to keep settings, logs and mods in the home folder then, not beside itself. The licence forbids others to publish it, so only the author puts it there. Later: `.deb`, Flatpak
- [ ] Android through GameNative and Winlator
- Put aside at the user's word: VR (`SYSTEMS.md`, "VR"), only when the user asks again
- [ ] Pictures of the real game still missing: damaged cars from near (the other 54 are on the user's disk, `D:\Windows\Pictures\Screenshots\driver-reference`, never in the repository)

Before any download: say what, from where, how big and under which licence, and wait for the user's yes. Long work on the graphics card only in small batches and after asking (it crashed the driver once).

# Details

## Written, not tried for long

Written on 2026-12-27 and 28; more in `WORLD.md` and `PICTURE.md`. What the original has is decided by a test against it (rule 10 of `../AGENTS.md`), so the user only has to say what is broken or odd there. What is ours (Modern, the menu, weather, photo mode, films) is a matter of the user's taste.

| What | Try |
|---|---|
| **Camera of the ram, the boost, bonnet and bumper, measured in the game** (2026-12-28, the user: the ram's camera was "za mocna", too strong) | hold Left Alt for a second and a half and let go: the camera glides ahead over the roof without turning; the throw is weaker than before (17 m/s, not 30); Left Ctrl at speed; C for bonnet and bumper |
| **The driver's eyes, looking back** (2026-12-28) | B until "Driver's eyes" (menu, View and instruments, Camera): the height, the sides (arrows), back; back also on the bonnet and the bumper |
| **Looking around** (2026-12-28) | behind the car: right stick down is back, aside is the side, letting go comes home; pressed: back; the mouse only turns around the car, stays a second and comes home; is it as fast as in the game? On the bonnet the mouse does nothing, as in the game |
| **Icons of the pad and the hint** (2026-12-28) | with a pad: the menu's last line, Controls, Buttons of the pad, the hint (X) and the sign beside the small map; the key above Tab without a pad: HINT folds into the panel and back |
| **Shift without the jerk** (2026-12-28, the user: "laguje", it lags) | take several cars one after another: no stop of the picture; the sharper textures of the new car come a moment later |
| **The upgrade of the boost's bar** (2026-12-28, the user's wish) | menu, View and instruments, "Upgrade of the bar": None 1.7 s to Level 3 5.7 s |
| Shift: camera and signs as in the game (2026-12-28) | Left Shift, then wait: the camera stays with the car; fly to the side with A, D or the mouse: it turns and leans; does it turn too fast with the mouse? The ring turns, the card slides in, no blue ring any more |
| The instruments are the game's own, with its movement (2026-12-28) | drive, hit a wall (the bar shakes and flashes), use the boost, go into Shift and back |
| **the list of 2026-12-28** (new) | speedometer: dark digits, the unlit ones faintly behind; Tab held: the map; the key above Tab: a hint; blue film tokens and garages (menu, Garages); mods (`MODS.md`); dents; police: hit a patrol car, listen for the siren; Shift: the colours at every height, its sounds; a hydrant under the car; "Time passes" and Mist (weather page), signs at night |
| **the new order of the menu** (new) | is everything where you look for it; the first screen, Cars, Controls, the film editor; mouse and pad |
| **the new graphics menu** (new) | Mode, Quality, Advanced with Custom; **Resolution on the real screen**: Fullscreen in another resolution, Alt+Tab out and back, Borderless, Windowed, F11 |
| **keys, mouse, pad** (new) | the camera with the mouse without a click: speed, how soon it goes back; in Shift the mouse flies; the pad: steering, triggers, right stick, how it shakes |
| **People walk as in the game** (new) | the walk of men and women from near, how they run aside from the car, whether feet slide or sink on hills |
| **Tanner** (new) | he and the other drivers now sit in the cars in every style, also after Shift; before only in Modern |
| **Instruments after the pictures of the game** (new) | the map under Tab (a larger half disc), a chase (red on the map, LOSE THE COPS), the hint, the song, the orange bar while boosting, the money after it changed; in Shift: the ring, the card of the car, the light on the car, the burning edges in Original, the green pulse |
| **Shift** (new) | Left Shift up, fly with W S A D and the mouse, up and down or the wheel for the height, Left Shift takes the car when let go, Z back to the own one; from 6 m up to 3.5 km |
| **Modern, the user's list** (new) | motion blur at speed, "Colour grade" in Graphics, Custom, Advanced (five of them; is "Warm film" right as the default?), headlights in the air at night and in rain, sparks at a wall, smoke of a drift, people close up; `PICTURE.md`, "2026-12-28, the user's list" |
| the square shadow from the film | gone? Drive in rain and storm and look at the road around the car |
| **speed** (new) | does anything vanish, blink or appear late: houses at corners, far cars and people, cars behind glass; is the jerk at a crash gone |
| walls and ramps | barriers of the motorway (they threw the car up), the entrance of the Golden Gate (an invisible wall, also in four other places), tunnel mouths, ramps and the ramp truck |
| other cars | dents, changing lanes and overtaking, lights at night, blows that no longer throw them through walls, the big crossing by the freeway |
| our car | the wheel after a hard front hit, indicators and their ticking, boost, the ram (Left Alt), state of the car |
| the city | traffic lights, things that fall over and their sounds, water from a hydrant, music, traffic, people |
| weather | snow and water that fall off while driving, snow that covers a standing car, blizzard, fog in the settings. Snow only changes the look and stays so (the user) |
| picture | Modern as a whole ("like a game from 2027"), real materials, FSR 4 and frame generation, "Best settings"; Original and Console with night, rain and snow; no yellow block in the sea beside a car on its side |
| the program | the menu with the mouse, levels of quality, the free camera, the photo mode, films (`film.md`). With which style should a new person start: now Modern |

## What LARecomp has and we have not

The user, 2026-12-28: "I want such features as they have, add to the to-do what we do not have yet". LARecomp is a recompilation of Midnight Club: Los Angeles; this is its own announcement, pasted by the user, nothing of it was tried or read as code. Written since then: textures from a folder and mods with switches (`MODS.md`).

| | Already here | To do |
|---|---|---|
| Picture | Vulkan, rays for shadows, bounced light and reflections, HDR, FSR 4, FSR frame generation, sun shafts, Anti-Lag 2, DLSS and NRD (not checked on a GeForce), 50 to 200 % drawn size | XeSS, FSR 3.1 without Direct3D 12 for Linux, NVIDIA Reflex, DLSS frame generation; very wide screens (21:9, 32:9) and where the instruments stand on them; sizes down to 128x72 for fun; own textures from a folder, and writing the game's out to be changed (`hd.rs` already reads larger ones) |
| Speed | physics apart from the picture (the same at any fps), loading in 1.3 s | |
| Online | nothing | all of it, and only after missions and traffic: driving together, a server anybody can run, a list of servers, chat, friends, traffic that is the same for all, number plates with names, leaderboards, tournaments, checks for fair play |
| Cars | 150 cars, paint, body, damage | own garage with names and order, number plate, height, camber and place of the wheels, tyres, colour of the lights, stickers and carbon, saving and sharing a look as a file |
| Cameras | chase, bonnet, bumper, the driver's eyes, free, photo mode, film editor | a mirror, hands on the wheel in the driver's eyes, distance, height and angle of every camera in the menu ("All cameras of the game 1:1" below comes first) |
| Controls | the game's keys and the user's changes to them, mouse look, pads with rumble, triggers of DualSense and Xbox, wheels with force, gears by hand | changing keys and pad buttons in our own menu (now only in the original's); speed of the mouse; the whole menu tried on a television |
| Comfort | pause menu, km/h and mph, the game's music, a log, the status on Discord | several saves and copies of them (there is nothing to save before missions), colour of the interface as HEX, own music from a folder (MP3, FLAC, OGG), loading mods from a folder with order and switches, difficulty |
| Installing | finds the game by itself, one zip | a program that updates itself, with a copy of the settings and the way back to the version before; a list of mods to choose from; the same on Linux |

## Cars from Forza

**Cars from Forza, ported into the engine** (the user, 2026-12-28: "we do it"). Begin with driversf-forza (MIT): its converter `forza2dsf` puts Forza's cars into the original game; whole copy: `git show 11a3d25:rebase/lib/driversf-forza/<file>`. Everybody uses the files of their own copy of Forza: no model, texture or sound of it goes into the repository or a release. The source is Forza Horizon 2 for Xbox One (the user, 2026-12-28). `forza2dsf` in our copy knows only the Xbox 360 files; the version of the end of December reads Forza Horizon 4 too, whose format is close, but its reader is GPL-3.0 (ForzaTech-extraction-tools), so nothing of it is taken; the format comes from what the FH2 modding community knows. Proposal: the engine takes the cars directly, not through Driver's format, so that shape and materials stay whole. First step: one standing car (shape, paint, glass) beside the same car of Driver.
**How it is built (the user agreed on 2026-12-28; the work itself is for later):** no program of its own. In the menu, Cars, "Add cars from Forza": choose the folder with the unpacked files (remembered like the game's), tick cars or take all, a bar shows the progress while one can drive on, finished cars appear in the list. The work is done by a second copy of ReDSF in the background, as with the small pictures of the cars, so a mistake there does not stop the game.
Each car is one file in `cars/` beside the program, in a format of ours with the version of the importer (old ones are offered to be made again); deleting the file removes the car. Other sources, for example Blender, can write the same format later.
Order: the command alone first (`ReDSF --import-car`) with one car, then lamps, wheels, the cabin and driving, the menu only when the cars look right, damage last. The program does not unpack Forza's files, and the text for players has to say so.

## Textures from Blender

**Textures made in Blender, for Modern** (the user, 2026-12-28: "later"). An idea, not worked out: make or bake better surfaces (colour, roughness, relief) in Blender and use them only in Modern. Original and Console stay as they are. The user once saw no change from 4x textures, so try it first on what the chase camera sees: road, facades.

## All cameras of the game

**All cameras of the game 1:1** (the user, 2026-12-28: "for later"): every view of the car (chase, further chase, bonnet, bumper, the driver's eyes), looking left, right and back, the camera of the ram, jumps, hard hits and Shift, the replay, the helicopter. Done on 2026-12-28: chase, bonnet, bumper, ram, boost (measured), the driver's eyes with their sides, back from the bonnet, the bumper and the eyes (read in the program; the eye agrees with a measurement) (`camera.rs`, `physics.md`). The sway of the bonnet, the driver's head and blows are written and measured (2026-12-28). Left: further chase, jumps, up to 0.4 degrees of the chase camera's direction after a blow, blows in films (`Vehicle::knock` is not in a take), replay, helicopter.
Where to begin: `visuals/camera/` in the game's scripts (`camera_functions.lua`, `cameraselection.lua`, `intelligentcamera/`), then `find Camera_` and `live` of `dsf-code`, then `photos` of `dsf-pair` side by side.
