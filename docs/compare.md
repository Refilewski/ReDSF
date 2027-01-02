# The real game and our engine in the same place

Goal: picture and driving 1:1 with the game. The reference is the clean game without mods (they have been off since 2026-12-26).

- **For Claude:** MCP `dsf-pair` (`mcp_server.py`): `start_game`, `state`, `cars`, `car`, `teleport`, `photos`, `drive`, `traffic`, `engine` (an order for our engine), `lua` (Lua in the game), `stop_game`.
- **For the user:** "The same place in the real game" in the engine's menu takes the real game to the same place and car. If the game is not running, it is started (about 1 min).
- **After a change in the engine, without the game:** `python shots.py --save` before and `python shots.py` after it: 17 pictures of both looks, day, night, rain, snow, storm and the bay, about 7 s. The same program gives the same pictures to the pixel, so any difference comes from the change.
- **Pictures for the main `../README.md`:** `python gallery.py` takes the scenes of `gallery.txt` again, signs them (style, quality and weather in the upper left corner, ReDSF in the lower right; the user's wish) and makes `images/` and `slider.html`, 45 s. Since 2026-12-27 fewer of them: no arrows, no DLSS 5, the game beside Original and Modern (`looks.jpg`), one picture taken apart (`layers.jpg`), `weather.jpg`, `modern.jpg`. Pictures of the real game are not signed ReDSF. Every new picture goes through it; a finished one: `--stamp FILE`. The game's side: `out/gallery/game-*.png`, taken with `photos`.
- Without MCP: `python pair.py picture shadows ao`. Pictures go to `out/` (not in the repository, they are from the game). Finished comparisons for the main `../README.md` are in `images/`, at the user's request.

## One script in both

`both.py NAME --again --steps` compares poses at the end of each physics beat. In the saved original traces, position advances in whole steps of about 33 or 42 ms, while our position advances through the beat. The original plan selects its beat by rounding the clock to 40 ms intervals. The step comparison takes the last original sample in that interval and our pose at its end. Orders retain their normal 60 fps timing. Other values are omitted in this mode. On `drive`, the largest z difference is 0.562 m, and on `shift_up` it is 0.099 m. The ordinary clock-time comparison and its distance baselines remain available. The two measurements answer different questions.

`both.py NAME --again --forward` also compares signed forward speed. The original projection uses the recorded horizontal velocity and forward axis, so pitch and vertical motion can affect it. Ours uses velocity along the car's forward axis. This is useful for finding the zero crossing in a reverse drive.
 (2026-12-29)

`python both.py NAME` plays a script of `try.py` (`plays/*.play`) in the running original, twice, and in ours (`--try`, no window), and prints: what happened in the original with its second, the script's own wishes asked of the original, and for each value when and how far the two part, beside how far the game's two runs part from each other. Only what is further apart than that counts. MCP: `play`, `situation`, `pace`. The game is started if needed and stays open; `both.py stop` closes it.

- **Again without the game:** `both.py --again NAME` holds the kept recording (`out/both`) against ours of today, about 4 s. `--events`: every sound with who started it.
- **Back to a situation:** `both.py save NAME`, `both.py back NAME`: car, paint, place, speed, bar of the boost, traffic and pursuits on or off, within 0.8 s (measured on the bridge). The mood is only written down, not put back; a pursuit under way is not kept.
- **The game's clock:** the main loop (0x85CF60) hands its list of tasks (0x85D820) the time since its last turn; the bridge hands over a fixed 1/120 s instead, as often as wanted. `--fast 5` is the usual pace; without a limit the car change takes 0.1 s instead of 0.6 and the way back to a place 0.3 s instead of 3.4. At 1/30 s a turn about 50 seconds of the game went by in one, at 1/120 s 9 s of driving with the preparation took 0.9 s. The same drive at the game's own clock, 5 times and as fast as it can: no further apart than two drives at its own clock.
- **As fast as it can** (`--fast 1000`, 2026-12-29): a standing car without traffic 150 times real time (53 before), with traffic 43 (22 before). One thread does all of it. 40 % of its time went into the code for the online game (0x4AA170), which ran in every turn; the bridge now lets it run 120 times a real second, as in ordinary play. Drawing costs nothing worth leaving out. A drive of 8 s with all its preparation takes 0.8 s, twelve in a row without a crash; a long run was not tried. How far the runs of the game part from each other is the same at 5, 20 and full pace.
- **When traffic is being checked, switch the game's random pursuits off** (the user, 2026-12-29): `traffic pursuits=false` of `dsf-pair`, `DSF.pursuits(false)` in Lua. Otherwise a chase that starts by itself drives through the measurement. Scripts of `both.py` do it at their start. Since 2026-12-30 such a pursuit does not even begin (`DSF_begin` in `game.lua`): patrols, suspicious cars and free pursuits are refused at their start and counted in `DSF.refused`; missions and `DSF.chase` work as before. Proven with a pursuit started on purpose, refused, and started again with pursuits on. Whoever switches traffic on by hand looks at the answer, which says "pursuits off".
- **Getting ready stays at 10 times** (`READY`): files load in real time, and at full pace a standing car falls asleep between two orders, so a teleport moved only its picture. The limit for changing the car counts steps of the game and was raised for the same reason. The default of `--fast` is still 5.
- In the Shift view the world's clock runs at a fifth, so measure the pace in a car.
- **Chance:** every state sown from a clock (0x866370) and every older state drawn from (0x866260, 0x8662A0, 0x8662E0, 0x866320) comes from one seed; Lua's `math.random` too. **A number that the game chose itself stays**: the lanes of a road are sown with the road's number (0x77BD90) and must come out the same each time. Until 2026-12-30 they got new numbers too, and drives in traffic crashed at the game's own checks of a lane (int3 at 0x77CB5A and 0x77ECDC), at every pace, after 14 to 130 s. Measured: with the numbers of ours for the lanes 6 of 9 such drives ended in a crash, with the game's own chance none of 2 (60 and 150 s), after the repair none of 4 of 150 s and 2 of 60 s with 34 blows. So neither the pace nor the blows were the cause. **The traffic does not repeat** with the same seed (5 and 6 cars in different places after 8 s, one try before that repair, not tried again). C's `rand` in other threads is not covered.
- **The start:** 28 s from the desktop to the city instead of 46. The bridge comes in as soon as the game draws (24 s; Lua exists only after 42) and leaves out Ubisoft's film (state 3 of 0x799890, the game's own answer to a missing file). The legal screen ends early, but only when no reference has waited for its file for half a second (0x188A6B8). One start measured, no crash. The 24 s of Ubisoft Connect stay.
- **The plate** (2026-12-30, the user's wish): `plate 1000` in a script puts flat, dry, endless asphalt 1000 m above the city under the wheels, in the original (`plate.py`, with Frida; found and first written by GPT) and in ours (`World::plate`). The answer to the rays of the four wheels is replaced (0xBCC990 for 0x8AF0D0) for rays that begin up there; everything below stays as it is. The height holds within 1 cm. **Only wheels stand on it**: a car on its roof falls through, and `both.py` then says so. `traffic 0` and `people 0` are needed. Scripts: `plate`, `plate_straight`.
  Trap: another car must not be made up there (it is thrown up and falls through), and a near teleport of 1000 m leaves the camera above the roof (both seen by the user). So `begin` changes the car in the city and goes up and down with the game's own teleport.
- **A car that waits stands on throttle and both brakes, in ours too since 2026-12-30.** Before, ours stood without throttle and set off differently: 7.3 m and 5.4 degrees apart on the plate, which was the measurement and not the car. Older numbers of `both.py` for drives from a standstill are too large because of it.
- **One table of all distances:** `distances.py` counts all kept recordings of `both.py` against ours of today and against the numbers accepted last (`distances.json`), and fails when one is further away than before. `--game` records anew in the original, `--save` accepts. A changed script or a missing recording is an error, not a pass.
- **Damage at the start** (2026-12-31): a car put against a wall was hurt after the repair of the teleport, so `play` repairs once more right before the first order (`resetDamage`, which zeroes physicsCar +0x11C8). Only the damage taken after the start is compared; a record that began damaged says so (`the original began with damage ...`). Not run in the game yet.
- **Two traps of the start, repaired 2026-12-30:** the height of a place is asked for the script's own car (an ambulance put down at the height of a Challenger stood 0.7 m in the road and was thrown 1.3 to 6 m away); and a wrecked car (damage 1) leaves the player in the Shift view, from where the next script gets its car as after the start of the game.
- **What the original understands:** car, paint, at, traffic, people, long; gas, brake, steer, hand, boost, ram, horn, speed, roll, shift, climb, fly, police, chase, want, tell. Anything else is refused. Traffic and people are only on or off there, and `fly` has not been tried. Not told by it: `horn`, `wheels`, `gear`. A script starts on the long bridge (-3045, -978.7, 172.5) unless it says `at`: straight and empty.
- **Traps:** a car that waits stands on throttle and both brakes, otherwise it falls asleep. A place with a wall near the way makes the game's own runs differ by 10 degrees and more. `startAbility` of Lua is free, `triggerAbility` of the car costs what the key costs.
- Most sounds are still numbers: only those whose name stands in the program, the scripts or our documents are named.

**On the plate** (Challenger, 2026-12-30; most apart, in brackets the game's own two runs): `plate` (bends, brake, handbrake, 9 s) 0.9 m (4.2), 1.2 degrees (2.6), 1.3 km/h (1.5). `plate_straight` (full throttle for 19.5 s, 1 km) 0.7 degrees (0.8), sideways 10 m at the end (5.1), and 5.8 km/h (0.5) when the car reverses after the brake: that one is ours.

First results (Challenger, bridge; most apart, in brackets the game's own two runs): `drive` 1.7 m (3.3), 2.6 km/h (1.5); `boost` in two tries 2.8 m (2.1) and 5.4 m (1.6), bar 4.7 and 3.6 points, and 57 km/h for the moment at 7 s in which the game brakes later after the throw; `shift_up` the switches in the same moment, 2.1 km/h (0.4) before it; `siren_police` siren and lamps in the same moments; `chase` 7.2 m, 6.3 km/h, and the game counts one police car where ours has two. Tests without the game: `check_both.py`, and the scene in `check_bridge.py` (both in `build.py`).

## State

**Picture: finished** (2026-12-26, no verdict from the user yet). Mean error per pixel (0-1); mean brightness differs by 0.0035 at most:

| Place | At the start | Now |
|---|---|---|
| street 1 (-432.7, 2009.1) and street 2 (-320.2, 1947.9), car 62 | 0.052 | 0.010 and 0.005 |
| street 2, cars 184, 280, 173 | | 0.006, 0.005, 0.005 |
| street 2, all 19 moods, again on 2026-12-28 | | 0.002-0.008, median 0.005 |
| motorway (-1706.5, -4090.5, 107.5) | 0.019 | 0.014 |
| (678, -2776.5, 177.5) | 0.019 | 0.009 |
| hills (-4264.6, 1248.4, 87.5) | 0.015 | 0.012 |
| centre (839.3, 2151.6, 137.4) | 0.015 | 0.012 |
| bridge (-3045, -978.7, 172.5) | 0.040 | 0.013 |
| 14 random places | | 0.003-0.018; a fence up close 0.022; under the high bridge 0.010; a phone box knocked over in the game 0.050 |
| **24 places again, 2026-12-28** (`measure.py`, no traffic; downtown a second time, because cars of the game stood in the first picture) | | 0.003-0.031, median 0.009; worst: trees close by, one of them a random place with grass and leaves |
| Console picture, 3 places and 7 moods; the 3 places again on 2026-12-28 | | 0.005-0.012; 0.007, 0.011, 0.015 |

What is left is small: leaves, drifting clouds, edges (FXAA, the game uses MLAA), thinner wires far away, slightly brighter distant spans and billboards, the colour of the bridge railing.
Not our mistakes: a phone box knocked over by a teleport onto the pavement, missing pillars in street 1 and the top of a tower in street 2 (the game hides them by mistake), exhaust smoke, the driver's hands, paper, tyre marks, traffic lights.

**Driving** (Challenger 62, from a standstill). With the same state of the car, forces, engine, brakes and rotation agree beat by beat to fractions of a per cent, also with the handbrake, in reverse and when starting.

| Test | Distance at the end, before and now |
|---|---|
| throttle and brake, 7 s | 4.4 → 1.8 m |
| throttle, brake and reverse, 7 s | 8.1 → 1.7 m |
| throttle and full lock, into a wall | 2.6 → 0.6 m |

**24 drives, 2026-12-28** (`measure.py drives`: cars 62, 173 and 276, four tests, each twice): on the way 0.58 m apart (median; 0.15 to 1.12), at the end 1.5 m (median; 0.6 to 9.9), speed 0.7 km/h (median). Far apart at the end only after walls: `turn` with 173 (5.0 and 8.3 m) and 276 (5.2 and 6.9), `slalom` with 62 (7.7) and 173 (4.9 and 9.9). The game's own two drives differ by up to 6 m in length, so one drive proves little. **Until that evening `pair.DRIVES` was overwritten by a second table of the same name** (the drives of the cameras), so `drive` of the MCP server knew none of the tests; the second one is called `VIEWED` now.

Hits against walls (`impulse`, `collide`) are fitted to 101 hits recorded in the game. Error 4 beats after the hit: rotation 18.8 → 6.9 °/s, speed 3.0 → 1.9 km/h. Found on the recordings:
- One hit speeds up the rotation by at most **0.35 rad/s**; the rest of the push goes into the path. Slowing the rotation down is not limited. Confirmed by measurements, not found in the game's code.
- The car does not bounce (0). Friction is 0.3 in a hard hit and almost zero when scraping.

## Measuring everything again

`python measure.py places|console|moods|drives|gallery` beside the running game (`gallery`: the game's side of the pictures of `gallery.py`; `place downtown`: one known place once more), `again [names]` only our pictures once more after a change in the engine (without the game), `sheets` the pictures and tables for the README. Numbers: `measured.json`. Traps met: `DSF.quiet` alone leaves cars in the picture for a while, so the script switches the traffic off; the game's list of moods has 74 entries, 19 are real ones.

## The cameras as tests (2026-12-28)

`python pair.py shift [flight]`: flights in Shift. `python pair.py cameras [again] [clean|wall|look]`: chase, bonnet, bumper and the driver's eyes, every step of 1/120 s; ours gets the motion of the game's car and the blows its camera felt, so only the cameras are compared. `again`: the recordings in `out/view-*.npz` once more, without the game (the first full run takes 2 min 17 s).

| Camera | Straight, bends, into a wall | Looking around |
|---|---|---|
| chase | eye 0.7-1.8 cm on average, at most 5; direction at most 0.41 deg | 2.8 cm on average, at most 53 cm and 2.5 deg, looking back during a crash |
| bonnet | 0.4 cm (always the same, in height); direction 0.03 deg, lean 0.01 | 0.4 cm; direction 0.31 deg, lean at most 1.0 deg when it comes back from behind |
| bumper | 0.4 cm, at most 7.7 for a moment at the blow | 2.9 cm, at most 15 (looking back); 0.45 deg |
| driver's eyes | 0.2 cm, at most 0.3; direction 0.14 deg, lean 0.06 | 0.3 cm, 0.23 deg |

Again on 2026-12-28 with the build after pull requests 1 to 3: the four cameras gave the same numbers.

Shift, four flights, the same evening:

| Flight | Eye, on average | Eye, at most | Direction, on average |
|---|---|---|---|
| `shift-street` (again 2026-12-30) | 0.09 m (1.07 before) | 0.33 m (3.96) | 0.2 deg (4.0) |
| `shift-back` (backwards at the street past houses, 2026-12-30, four places) | 0.05 to 0.73 m (before the repair 2.2 to 11.9) | 0.3 to 1.9 m (10 to 43) | 0.0 to 0.7 deg |
| `shift-high` | 2.25 m (0.5 %) | 19.8 m, for a moment while rising | 0.3 deg |
| `shift-down` | 0.38 m (1.8 %) | 5.1 m | 0.7 deg |
| `shift-top` | 0.75 m (0.4 %) | 5.1 m | 0.3 deg |

**Past houses** (2026-12-30): the game holds the middle of the picture 3 m inside of the outline of the roads (0x7C0500, 0x7DD430) and turns the eye round the corner that hides it (0x7B7330). Ours does the same now; sideways and ahead 0.2 to 1.0 m apart on the average (at most 2.4). **One flight still differs by 20 m, and by luck:** on the hill, straight on into an edge. The game stops the flight when an edge takes more than 0.39 m of one step (0x7C0180, 0.15 squared metres). There ours lost 0.40 m and stood still for a moment, the game about 0.26 m and flew on: it depends on where within a step the edge is met.

**Under decks** (2026-12-30; the function found by Timmy, the user's ChatGPT, the rest by Claude): the game rolls a ball of 1 m from 2 m over the middle towards the eye, and from the height of the middle straight up over the eye, to 12.5 m above it. What it touches first, less 0.1 m, is how high the eye may be; the height goes 0.07 of the way there in each step (0x7B6170), and the lift of a flight falls away. 3 m above the ground count more than a deck. As a line instead of a ball the eye was exactly 1 m too high.
The same flight (up, 0.6 s ahead, 1 s back) in both, height of the eye after the way up:

| Place | Clearance | Apart on average | At most |
|---|---|---|---|
| (-816, 1823) | 5.8 m | 0.01 m (whole eye 2.51 before) | 0.25 m (6.28 before) |
| (923, -3718) | 6.8 m | 0.01 m | 0.25 m |
| (-1627, 727) | 7.0 m | 0.02 m | 0.33 m |
| (1345, -3603) | 7.5 m | 0.01 m | 0.15 m |
| (-3033, -2541) | 7.9 m | 0.33 m | 2.89 m: the game's deck reaches about 5 m further than our boxes |

Two more places could not be tried (the car rolled away). Without the game: `check decks`, 153 places with something over the eye (`decks list` prints them for a flight in the game).

An earlier sentence here said "at most 0.5 % of the height"; that holds only for the average of the high flights. At street height the eye was 4 m and 8 deg off until 2026-12-30: the edge of the roads, which only the game kept (above). The angle of view agrees except in the first step (60 deg in the game, ours already 90); the lean had the opposite sign in the two columns of the table until 2026-12-30 (only in the script, the picture always leaned the right way). Not in the MCP server and not in `check_bridge.py` yet.

## Things on the street (2026-12-28)

`python scenes.py 66 71`: the camera of the game's cutscenes against ours, moment by moment; plays each scene in the running game in its real time. `--again` compares the last recording without the game. Results: `film.md`, "The game's cutscenes".

`python things.py [how many] [x z]`: ours looks for things with a free way to them, the game drives into the same ones at 17-20 m/s, and its own watch (`PropSystem.AddWatch`) says what was knocked over. 13 blows: no damage in 11, no loss of speed in 11 (`WORLD.md`, "Damage"). Again the same evening, 11 blows (2 more places did not work): no damage in 10, no loss of speed in 9; the one with damage (0.011, 1.15 m/s at once) passed 2.5 m from the thing, so it hit something else beside it. The car is put back afterwards, repaired.

## Next: driving

After every change run `check game` and the same tests again.
1. **Along walls** (2026-12-28: the game's own law of the blow with friction 0.294, less at low speed; one blow turns the car by at most 0.35 rad/s; for 2 s after a hit the turning loses 5 % a beat): most drives into walls now end 0.05-1.3 m from the game's. Left: moving on along a wall the game turns about 8°/s a beat, ours 5 (the old suspect `contact.corner` 0x894060 is recorded with Frida on 2026-12-29 in two drives into walls: it changed the contact in 2 of 397 calls, so it is hardly the cause of the slower turning along a wall; contact.change itself changed 277 of 397); heading 150 with the wheel at 0.3 still ends 21-23 m apart after four hits; the slalom is 0.96 m apart at 5 s, later the heading differs.
2. The game knocks over bollards, bins and lamp posts, and each takes 3-6 km/h. Ours does so since 2026-12-27 (`engine/src/props.rs`), with its own masses; not compared with the game yet.
3. Falls into nothing in 10 drives: 2 → 5, too few to judge. (Being stuck was a mistake of the test, corrected 2026-12-27.)

How to look: `Pair.drive` leaves the whole state of the game's car before and after each beat in `Pair.whole`. Saved as `.dsflog` it is read by `check beat FILE 62`: a line for each beat, the game next to ours. `check hits 62 FILES` does the same for hits.
To record the hits again: full throttle for 3.6 s from (-432.7, 2009.1), headings 25-220.

Not checked: driving in cars other than 62, 173 and 276, the picture while moving, "The same place in the real game" with the game off, switching off pursuits during one, Original on a card without ray tracing, a real console.

## What it can do

- **Start without the menu**: a copy of the saves, the game, "Story", an answer to the message about Ubisoft's server. About 60 s from the desktop to the city, without keyboard or mouse.
- **Same car and paint** in about 1 s. **Teleport** in 2-4 s: car repaired, standing, its centre of mass in the same place to 1 mm. The game's camera or any other.
- **11 views**: picture, black and white, light, ambient, sun, shadows, colour, lighting, depth, normals, AO. A row: game, ours, difference (grey = the same), and what the eye notices of it (NVIDIA FLIP: black nothing, yellow a lot). The mean error says how far the numbers are, FLIP whether a person would see it. Seven places on 2026-12-27: FLIP 0.044-0.082, with leaves close by 0.145. What stands out most: exhaust smoke, things on roofs that the game leaves out from afar, leaves, the ridge of the hills. For both programs they are worked out in the same way (`views.py`).
- **Console picture** (`photos console=true`): for the time of the picture the bridge puts the last step of the "PostProcess Enable" mod into the game. The game's files stay clean.
- **Driving**: the same throttle, brake, steering and handbrake every 0.04 s in both programs, and a table of differences. Ready tests are in `DRIVES` in `pair.py`.
- **Traffic**: cars, pedestrians and pursuits are switched off separately. Pursuits are off by default.
- **Hot reload**: `game.lua` and the bridge (`build.py`, the game may be running) replace themselves at the next command.

A new picture: `state` (`start_game` if the game is off), `traffic` off, `car 62`, `teleport x=-432.7 z=2009.1 heading=120`, `photos`. The game must not be in the pause menu. The views `colour`, `sun` and `shadows` show where a difference comes from.
Mood in the game: `lua` with `moodSystem.applyMood('Fog',0)`, back with `moodSystem.removeMood('Fog',0)`. Wait 9 s before the picture, because the game's eye adapts.

The horn (2026-12-29): bit 8 of the last number of a plan presses it (`press` in `lamps.py`). Give throttle, brake and handbrake with it: a car that only stands falls asleep, the plan stops and the key stays down. A siren switched on through Lua (`activateSiren`) behaves differently from the key: scripts switch it off again.

**Straight into the save** (the user's wish, 2026-12-29): `rebase/original.bat` starts the original with sound, passes the first page and the menu and loads the last save ("Story"); the saves are copied first. Measured, 47 s: 0-24 s until Ubisoft Connect starts the game proper, 24-44 s its film (`ubisoft.bik`, 12 s), the legal screen (a wait of 5 s, 0x799B70) and loading, 44-47 s menu and city. Since that evening the film is left out and the legal screen shortened, 28 s: "One script in both".

## Every draw of the original (`draws.py`, 2026-12-31)

`python draws.py record NAME` starts the game, goes into the city and keeps every Direct3D call, with the shaders, their constants and the textures (apitrace 15.0.1, MIT; about 300 MB, `out/draws`, never in git). `show NAME [FRAME]` lists a frame: each target with its draws, triangles, shaders and textures. `picture NAME [FRAME]` draws the frame again without the game (19 s), `after NAME CALL...` shows the target after single draws: the city before the effects, the clouds, the interface. `calls NAME FROM TO` prints the calls with all numbers.

- First recording: 2097 frames, 11 million calls. A frame above the city: 1058 draws with 419 166 triangles into the main target, then 20 or so steps of the picture's effects, one draw each, then 128 draws of the interface.
- The game's folder stays as it is. The game starts itself a second time through Ubisoft's launcher, so its second process is held at the first instruction until apitrace is in it.
- A killed start leaves `UbisoftGameLauncher.exe` behind, and then the game does not start again: close that one.
- The game's film writes into textures it locked long before. apitrace's player does not know those addresses and falls, with every driver, DXVK 3.2.1 too. `draws.py` leaves these writes out (189 in the first recording), then all 1917 frames play; only the film is missing. DXVK is not needed: 13 pictures compared with Windows' own Direct3D 9, 12 the same, one differs by 16 of 255 at most.
- In the list, state blocks also set shaders and textures, which the list does not follow.
- Test: `check_draws.py`.

## How it works

- `src/bridge.cpp` (`dsf_bridge.dll`) sits in the memory of the game: it runs Lua, saves any drawing pass, puts in the controls and skips the menu. It talks through the pipe `\\.\pipe\dsf-bridge` and writes nothing to the game's folder.
  `attach.exe` loads a copy of it from `%TEMP%\dsf-bridge`. An older version gives the original code back to the game and stays idle.
- `game.lua`: commands on the game's side. `pair.py`: both programs together. `engine/src/remote.rs`: our engine without a window (`ReDSF.exe --remote`).
- Tests without the game: `build.py`. With the game in the city: `python check_mcp.py game` (about 1 min). **Run with the game on 2026-12-27 after the tidying: pictures, teleports, moods of the camera and drives work.** One name left in Polish in `game.lua` broke every command; the test without the game now looks for such names. "The same place in the real game" (in the engine's menu) was not tried.
- The same day new places were compared, with the free camera of both programs (`Pair.shoot(eye=…)`): the bay from 12 and 70 m 0.011-0.012, the city from the air 0.012, postcard view 0.006, two garages 0.004-0.006. The view from the postcard place towards the bay has 0.030: leaves of a tree close by.

Found in the running game:
- Numbers of drawing passes change from frame to frame, so a picture is repeated until it hits (up to 9 times). Number -2 writes the state of every draw to a `.state` file: shaders, constants and texture filters. A third line `"x y"` says which draws paint that pixel.
- The player's controls go in at 0x8735D0 (every frame, it wakes a standing car), the angle of the wheels is worked out in 0x8AF860 (+0xDC, opposite sign to ours), the physics step is 0x8C0DF0.
- A standing car falls asleep: a teleport then moves only its picture and not its body. Only the pedals wake it (`Pair.wake`).
- The game takes a camera of our own only while time runs; time has to be stopped afterwards.
- Alpha of the 16F picture = 1.0693 / distance − 0.00005. Light has the same units in the game and in ours.
- When the car does not wake up (`The car in the game does not wake up`), the game may be in the pause menu (its list of passes then has about 30 entries). The user leaves it.
- The command `road x z` of our engine puts the car on the nearest road, along it: good for random places.
- Without a given paint the game picks a random colour, so `game.lua` always gives one.
- Shadows reach the value of a field in the game's table + 75 m. The field: `int(((v clamped to ±4500) · 38/9000 + 19) / 2)`, row from `z`, column from `x` (0x6AC3C0). 150, 275, 325, 375 and 425 m confirmed to 1 cm; 225 m not measured.
- Moods can only be put on top (`Mood.new`, `Mood.addMoodUserDefined`). `difftextureintensity` does nothing on PC.

Sources: layout of the message page from dsf-enhanced (MIT), making a car and the camera from driversf-forza (MIT).

**Boost and ram beside the game** (2026-12-28): drives `boost` and `ram`; the last number of a plan has bits: 1 handbrake, 2 boost, 4 ram. In the game Lua presses the key, ours starts exactly in the beat in which the game did. Pictures now also have the smoke of the exhausts. **Shift is not in there yet**: its speed, camera and signs were compared by hand on 2026-12-28.

**The jump off the ramp truck** (2026-12-28): `check jump FILE` drives ours against a recording. On the truck 0.1-0.25 m from the game, highest point 160.53 and 160.77 m, on average 0.41 m over seven recordings. Left: at full speed ours flies 0.3-0.7 m lower; after landing the game lifts the nose faster; drives beside the middle of the deck differ more.

**Off the metal ramp** (2026-12-30, the ramp at (-2509, -286)). `check leap FILE X BEATS [car]` takes a recording of `car.step` (`record.py play ramp car.step --runs 3 --out ramp`), begins ours with the game's whole state in each of the six beats before the car reaches X, and drives on with the game's pedals. It is a test of `test.py` too ("leap"), left out without the recording.
- The run-up on dirt: 0.00 to 0.06 m and 0.0 degrees apart after 20 beats. So the 4 m to the side in `both.py ramp` come from the start: the game itself leaves the same standstill with headings up to 3.5 degrees apart.
- Over the ramp and down, 1.5 s, five recordings at 62 to 93 km/h: on the average 0.2 to 0.9 m apart, highest point -0.05 to +0.16 m, speed +0.5 to +3.9 km/h (ours faster), heading after landing 2.3 to 7.3 degrees apart; two drives of the game differ by up to 8.3.
- What was wrong: ours counted a blow with the mass of the handling data; the game gives the body 1.7329255 times as much (0x8AE650 through 0xBD1440) and leaves the turning inertia. Ours lost 10 to 20 km/h on the ramp and leaned too much. And a corner of the body that lay just inside the front edge of a sheet was pushed back by that edge (93 to 22 km/h); of 192 touches of the game on the ramp none is steep, so a point there is lifted now.
- Tried and left out: min(25 x depth, 1.5) m/s that the game takes off the speed at the point (0xBF16C0). It changed nothing on the average, ours already lifts the body by its depth.

**The screen must be on** (2026-12-30): with the monitor asleep or the session locked the original stopped counting ("does not run Lua now", its window does not answer); with the screen on again and the game started anew the same script ran.
