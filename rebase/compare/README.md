# The real game and our engine in the same place

Goal: picture and driving 1:1 with the game. The reference is the clean game without mods (they have been off since 2026-12-26).

- **For Claude:** MCP `dsf-pair` (`mcp_server.py`): `start_game`, `state`, `cars`, `car`, `teleport`, `photos`, `drive`, `traffic`, `engine` (an order for our engine), `lua` (Lua in the game), `stop_game`.
- **For the user:** "The same place in the real game" in the engine's menu takes the real game to the same place and car. If the game is not running, it is started (about 1 min).
- **After a change in the engine, without the game:** `python shots.py --save` before and `python shots.py` after it: 17 pictures of both looks, day, night, rain, snow, storm and the bay, about 7 s. The same program gives the same pictures to the pixel, so any difference comes from the change.
- **Pictures for the main `README.md`:** `python gallery.py` takes the scenes of `gallery.txt` again, signs them (style, quality and weather in the upper left corner, ReDSF in the lower right; the user's wish) and makes `images/` and `slider.html`, 45 s. Since 2026-12-27 fewer of them: no arrows, no DLSS 5, the game beside Original and Modern (`looks.jpg`), one picture taken apart (`layers.jpg`), `weather.jpg`, `modern.jpg`. Pictures of the real game are not signed ReDSF. Every new picture goes through it; a finished one: `--stamp FILE`. The game's side: `out/gallery/game-*.png`, taken with `photos`.
- Without MCP: `python pair.py picture shadows ao`. Pictures go to `out/` (not in the repository, they are from the game). Finished comparisons for the main `README.md` are in `images/`, at the user's request.

## State

**Picture: finished** (2026-12-26, no verdict from the user yet). Mean error per pixel (0-1); mean brightness differs by 0.0035 at most:

| Place | At the start | Now |
|---|---|---|
| street 1 (-432.7, 2009.1) and street 2 (-320.2, 1947.9), car 62 | 0.052 | 0.010 and 0.005 |
| street 2, cars 184, 280, 173 | | 0.006, 0.005, 0.005 |
| street 2, the other 18 moods | | 0.003-0.008 |
| motorway (-1706.5, -4090.5, 107.5) | 0.019 | 0.014 |
| (678, -2776.5, 177.5) | 0.019 | 0.009 |
| hills (-4264.6, 1248.4, 87.5) | 0.015 | 0.012 |
| centre (839.3, 2151.6, 137.4) | 0.015 | 0.012 |
| bridge (-3045, -978.7, 172.5) | 0.040 | 0.013 |
| 14 random places | | 0.003-0.018; a fence up close 0.022; under the high bridge 0.010; a phone box knocked over in the game 0.050 |
| Console picture, 3 places and 7 moods | | 0.005-0.012 |

What is left is small: leaves, drifting clouds, edges (FXAA, the game uses MLAA), thinner wires far away, slightly brighter distant spans and billboards, the colour of the bridge railing.
Not our mistakes: a phone box knocked over by a teleport onto the pavement, missing pillars in street 1 and the top of a tower in street 2 (the game hides them by mistake), exhaust smoke, the driver's hands, paper, tyre marks, traffic lights.

**Driving** (Challenger 62, from a standstill). With the same state of the car, forces, engine, brakes and rotation agree beat by beat to fractions of a per cent, also with the handbrake, in reverse and when starting.

| Test | Distance at the end, before and now |
|---|---|
| throttle and brake, 7 s | 4.4 → 1.8 m |
| throttle, brake and reverse, 7 s | 8.1 → 1.7 m |
| throttle and full lock, into a wall | 2.6 → 0.6 m |

Hits against walls (`impulse`, `collide`) are fitted to 101 hits recorded in the game. Error 4 beats after the hit: rotation 18.8 → 6.9 °/s, speed 3.0 → 1.9 km/h. Found on the recordings:
- One hit speeds up the rotation by at most **0.35 rad/s**; the rest of the push goes into the path. Slowing the rotation down is not limited. Confirmed by measurements, not found in the game's code.
- The car does not bounce (0). Friction is 0.3 in a hard hit and almost zero when scraping.

## The cameras as tests (2026-12-28)

`python pair.py shift [flight]`: flights in Shift. `python pair.py cameras [again] [clean|wall|look]`: chase, bonnet, bumper and the driver's eyes, every step of 1/120 s; ours gets the motion of the game's car and the blows its camera felt, so only the cameras are compared. `again`: the recordings in `out/view-*.npz` once more, without the game (the first full run takes 2 min 17 s).

| Camera | Straight, bends, into a wall | Looking around |
|---|---|---|
| chase | eye 0.7-1.8 cm on average, at most 5; direction at most 0.41 deg | 2.8 cm on average, at most 53 cm and 2.5 deg, looking back during a crash |
| bonnet | 0.4 cm (always the same, in height); direction 0.03 deg, lean 0.01 | 0.4 cm; direction 0.31 deg, lean at most 1.0 deg when it comes back from behind |
| bumper | 0.4 cm, at most 7.7 for a moment at the blow | 2.9 cm, at most 15 (looking back); 0.45 deg |
| driver's eyes | 0.2 cm, at most 0.3; direction 0.14 deg, lean 0.06 | 0.3 cm, 0.23 deg |

Shift: 0.4-2.2 m on average, at most 0.5 % of the height; the lean has the opposite sign in the two columns of the table (a convention, not repaired in the script). The angle of view agrees everywhere. Not in the MCP server and not in `check_bridge.py` yet.

## Things on the street (2026-12-28)

`python things.py [how many] [x z]`: ours looks for things with a free way to them, the game drives into the same ones at 17-20 m/s, and its own watch (`PropSystem.AddWatch`) says what was knocked over. 13 blows: no damage in 11, no loss of speed in 11 (`../engine/WORLD.md`, "Damage"). The car is put back afterwards, repaired.

## Next: driving

After every change run `check game` and the same tests again.
1. **Along walls** (2026-12-28: the game's own law of the blow with friction 0.294, less at low speed; one blow turns the car by at most 0.35 rad/s; for 2 s after a hit the turning loses 5 % a beat): most drives into walls now end 0.05-1.3 m from the game's. Left: moving on along a wall the game turns about 8°/s a beat, ours 5 (suspect: `contact.corner` 0x894060); heading 150 with the wheel at 0.3 still ends 21-23 m apart after four hits; the slalom is 0.96 m apart at 5 s, later the heading differs.
2. The game knocks over bollards, bins and lamp posts, and each takes 3-6 km/h. Ours does so since 2026-12-27 (`engine/src/props.rs`), with its own masses; not compared with the game yet.
3. Falls into nothing in 10 drives: 2 → 5, too few to judge. (Being stuck was a mistake of the test, corrected 2026-12-27.)

How to look: `Pair.drive` leaves the whole state of the game's car before and after each beat in `Pair.whole`. Saved as `.dsflog` it is read by `check beat FILE 62`: a line for each beat, the game next to ours. `check hits 62 FILES` does the same for hits.
To record the hits again: full throttle for 3.6 s from (-432.7, 2009.1), headings 25-220.

Not checked: driving in cars other than 62 and 173, the picture while moving, "The same place in the real game" with the game off, switching off pursuits during one, Original on a card without ray tracing, a real console.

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
