# Done: what of the real game is in the engine

Everything of Driver: San Francisco (PC, 1.04) that `rebase/engine` already does, and how it is known. What is missing: `TODO.md`. How each thing works: the document in the last column.

**How it is known**

- **measured**: the same thing was done in the running game and in ours and the numbers were compared
- **program**: read in `Driver.exe`; the numbers are the game's, but it was not compared side by side
- **files**: read from the game's files or scripts, so it is the game's own data
- **ours**: written by us in the place of something of the game that is not known or not read yet

After every finished point: a line here, the point out of its file in `tasks/`.

## City and picture

| What | How it is known | Document |
|---|---|---|
| The whole city: 532 cells, full detail to 900 m, the game's simple blocks beyond | files, checked against a second reader: 0 differences | `WORLD.md`, `FORMATS.md` |
| Light stored in the files (vertices, blocks, ground), shadows of the sun with the game's reach for each part of the city | measured | `PICTURE.md`, "Original" |
| Paint, glass, lamps, people, sea, sky, haze, glow, exposure as in the game's shaders | measured | `PICTURE.md` |
| All 19 moods with their colour tables | measured | `PICTURE.md` |
| The picture of the consoles (colour table, grain, dark frame), which the PC version left out | measured | `PICTURE.md` |
| Night: headlights that begin at the car, beams in the air in every look, 9402 street lamps with a glass under their housing, shine on dry asphalt (Modern) | ours | `PICTURE.md`, "Night, trees and air" |
| Original up to 2.3 times as fast on weak cards (night, rain); drops instead of lines of rain, drops on the lens (Modern) | measured on one card | `SYSTEMS.md`, "Original on weak cards"; `PICTURE.md` |
| Modern: twice the leaves, wind in the trees, pollen and moths; textures chosen by the memory the card has free | ours | `PICTURE.md`, the same place |
| Pictures follow the beat of the screen on Windows and Linux too; the dares are read while loading, not on the road | ours, tested with the times from a player's log | `tasks/picture.md` |
| The own moods of the heights of Shift | files | `WORLD.md`, "Shift" |
| Exhaust from 137 of 150 cars, with the game's numbers and picture | files | `WORLD.md`, "Boost" |
| Tyre smoke: the game's texture and amount; how it moves is ours | program | `physics.md` |
| Police in a chase: they come fast, pass, stop ahead and beside and brake instead of pushing, 2027-01-01. Compared with the running original on five drives; ours keeps its place beside the player more steadily | measured | `WORLD.md`, "Police" |
| Drivers sound the horn for the game's two reasons at a player off his lane, wait behind a standing car and then go round it, 2027-01-01 | reasons: program; the way round: ours; **not compared with the running game** | `WORLD.md`, "Horns and standing cars" |
| People on the pavement walk round standing cars instead of into them, 2027-01-01 | ours | `WORLD.md`, "Horns and standing cars" |
| "Beyond the original", off by default: police levels, roadblocks, a helicopter with fuel, the hidden ASYM Desanne in traffic, 2027-01-01. Rules of the chase after the mod Felony Rework, retold, no code of it | ours | `WORLD.md`, "Beyond the original" |
| What a chase says on the screen: "LOSE THE COPS" only for 7 s, the sum an escape pays, "LOSING THE COPS IN", "BUSTED IN"; caught: thrown out into Shift without the car, 2027-01-01 | files | `WORLD.md`, "Police" |
| Mirrors in the cabin: in Original as in the game (they show no street behind); in Modern all three show it, turned towards the driver, 2027-01-01 | Original: seen beside the game; Modern: ours | `tasks/cameras.md` |
| Lamps and beacons of the cars behind glow in the mirrors, and without ray tracing Modern's mirrors show the street too, 2027-01-01 | ours | `tasks/cameras.md` |
| Smoke (tyres, exhaust, dust) fades over the last 0.25 m before a surface, so no hard line where it meets the road or a car: `saturate(distance*4)` of the game's soft particles, in Original and Console (`smoke.frag`; Modern keeps its own softer 0.45 m), 2026-12-31. Not measured beside the game yet | program | `FORMATS.md`, "Order of drawing" |
| Modern: photographed grass, earth and rock on the ground, blades of grass near the camera, 2027-01-01 | ours | `PICTURE.md`, "Ground and grass" |
| Modern: headlights that come on by themselves in tunnels, police beacons that light the walls; wipers that move in the rain, in both looks, 2027-01-01 | ours; 34 of 38 cars looked at have wipers that are found | `PICTURE.md`, "Tunnels and wipers" |
| "Fuller streets", off by default: benches, plants, bins, cafe tables, boats, sea lions and birds, 2027-01-01 | ours | `WORLD.md`, "Beyond the original" |

## First start, weak and old computers (2026-12-31)

All of it is ours; the original has nothing like it.

| What | How it is known | Where |
|---|---|---|
| Page "First settings" at the first start (also from About): mode, quality, dynamic resolution, textures, window, language, weather and traffic, sound, controls. The program chooses only the quality, for the card and by how long the city behind the menu takes; **the mode is always the player's** | tried in the real window on an RX 9070 and on the card inside a Ryzen (`check_first_start.py`) | `menu.rs`, `drivers.rs` |
| Dynamic resolution: a setting in Graphics, Off or a pace of 30 to 144. The drawn size goes in steps down to 52 % while the card is too slow, and up again. On at the first start (60), off stays off. Not in films, photos and VR | card in the Ryzen, Original High, 720p: 24 to about 41 fps when 30 are wanted and 58 with the smallest size (`check_ease.py`) | `pace.rs`, `Ease` |
| Full detail of the city up to 450, 650 or 900 m (Advanced). It hardly costs time, but 200 MB of the card's memory; by itself 650 m under 3 GB | measured on the Ryzen's card | `render.rs`, `FAR` |
| Larger textures (folder hd) only as large as the window and the card can use: the game's own below 1000 lines or 5.5 GB, 2x below 1800 lines or 9 GB, else 4x | unit tests; memory not measured | `hd.rs` |
| Dents no longer take every core: a quarter of them, after everything else. "Best settings" go by the card too | crashes on one core: longest picture 7.5 to 3.1 ms, over 3 ms 40 to 1 of 3936 | `jobs.rs` `aside`, `main.rs` `best` |
| Vulkan 1.2 with three extensions is enough. No ray tracing, FSR 4 and DLSS there | played with a card that pretends (`DSF_VULKAN=1.2`), 0 Vulkan errors; no real old driver tried | `gpu.rs` |
| A driver from before about January 2024 is asked about once, before the game loads, with the maker's page. A card that cannot run ReDSF is named, with the reason | tried with `DSF_DRIVER=old` and `none` | `drivers.rs` |
| Cards inside processors work out the colours at the drawn size, as phones do | Ryzen's card, Potato: 5.5 to 5.0 ms, the picture a little softer | `render.rs` |

## Driving

| What | How it is known | Document |
|---|---|---|
| All 150 cars with their own numbers | files | `FORMATS.md` |
| 25 steps a second, one tyre formula, the grip's delay at low speed, the hidden help in a slide | program and measured (recorded drives, step by step) | `physics.md` |
| Engine, gears, clutch, brakes, springs, handbrake, reverse | measured | `physics.md` |
| The road under the wheels, its height and kind | measured | `physics.md` |
| Steering from keys and pad, dead zones | program | `CONTROLS.md` |
| Blows against walls: no bounce, friction, at most 0.35 rad/s of turning a blow | program and measured (101 blows) | `WORLD.md`, "Physics" |
| A scripted boost release drains for another 0.1 s before regeneration (2026-12-30) | measured from two saved original runs: 118.0005 at 3.5 s, 115.2005 at 3.6 s. `both.py boost --again` now differs by at most 0.616 points over the whole script, including the later ram (4.986 before). Manual release timing not separately measured | `WORLD.md`, "Boost" |
| Boost: bar, pressure, torque, losses | program and measured | `WORLD.md`, "Boost" |
| On material 0x38, the player builds an extra drag factor from forward travel and the share of wheels on that material (2026-12-30) | program: 0x8C0C50 and 0x8BE410; `ground_drag_tests` cover buildup, decay and player-only force. Live buildup and the runtime warmup threshold remain unmeasured | `physics.md` |
| Air drag and rolling resistance are scaled by the speed limiter, so with full throttle they fade from 90 % of the top speed (2026-12-30; 0x8BE410, 0x8BA760, 0x8BC4D0, Timmy and driversf-forza `handling.md`) | rolling resistance measured: `both.py plate_straight --again` with the Challenger, within 0.24 km/h of the game from 10 to 19.9 s (the game's own two runs 0.4); its top speed 192.3 km/h (limit 191.5, before 186.5). Air drag only read: the Challenger has none (p509 0), no recording of a car with it | `vehicle.rs`, `forces` |
| Bits and sparks of a crash: from 5.75 m/s into a thing its bits, small ones in the colour of the paint, below that sparks only when it scrapes (2026-12-31) | rules and numbers recorded in the running game, the same numbers in ours (`crash::tests`; `wall.play`: one blow, 13.5 m/s, scale 0.067, then only scraping; none in six ordinary drives). The look of a spark's trail is ours, pictures not compared side by side | `tasks/crash.md`, `crash.rs`, `debris.rs` |
| Lamps break when their panel is hurt over 0.1 at their place, throw glass in their colour and go dark, 2026-12-31; built for other cars and replays too, not looked at there. In the recorded crash of the Challenger the same four | measured (one car), program | `tasks/crash.md` |
| Scraping takes the paint off and does not dent, blows dent and take no paint off, 2026-12-31: two recorded steps within 0.0004 | measured, program | `tasks/crash.md` |
| Look of dents and scratches after the game's own shader, in every style, 2026-12-31. Not put beside the original's picture | program | `tasks/crash.md` |
| Shards and the puff of glass are lit by the city's light map and the sun of the mood, no longer a flat 0.9, 2027-01-01 | program, pictures beside the original | `tasks/crash.md` |
| A blow spreads by the size of the collision box, parts of the front and rear take the dents of their structure (the bonnet stays shut), the windscreen bursts with the same blow, 2027-01-01. The mirror still stays whole | measured: 14 blows of one car within 0.0042, the formula on 17 parts to 2e-7 | `tasks/crash.md` |
| Blows between a heavy and a light car: at most 4000 more than the lighter one (was 6931.7); wheels of one axle pair by place, right for six wheels. Both found by Timmy, 2026-12-31 | files, program | `WORLD.md` |
| The bar fills again from the moment the ram is let go, also during the throw (2026-12-30, Timmy's patch) | measured: `both.py boost --again`, the gap to the game's recording stays within 0.32 points from 6.4 to 7.8 s | `../ReDSF-timmy3/FINDINGS.md`, `main.rs` `step` |
| During charge, excess speed is corrected against the lower of the car top speed and 71.5264 m/s (2026-12-30) | program: 0x7ABA83 and 0x8CFAD0; unit tests cover the car and global limits and charge-only correction, `try.py --built ram_limit` passes. High-speed original comparison not measured yet | `WORLD.md`, "The ram" |
| The ram braking delay and initial ramp follow the saved `boost` drive (2026-12-30) | `both.py boost --again`: maximum speed difference 3.26 km/h, down from 56.18; the original varies by 5.22. A focused test detects removal of the delay. Other charge lengths and cars remain unmeasured | `WORLD.md`, "The ram" |
| Swept translation checks for stationary props | Synthetic crossing and diagonal miss tests pass. A bollard between two car poses is detected, including a slow stop. Existing `fall_over` passes. Native continuous collision behavior remains unmeasured | `physics.md` |
| Saved movement cadence measured with `cadence.py` (2026-12-30) | On `drive`, 146 moves match 4 or 5 ticks at 120 Hz within 0.2 ms. On `plate_straight`, 546 do. A whole-beat engine experiment was reverted after a bollard collision failed | `physics.md` |
| Physics-step pose comparison in `both.py --steps` (2026-12-30) | The original moves a whole step at once. Comparing end-of-beat poses gives maximum z differences of 0.562 m on `drive` and 0.099 m on `shift_up`. Clock-time distance baselines remain unchanged | `compare.md` |
| Held controls in `both.py` follow the original plan's 40 ms beats (2026-12-30) | The saved `drive` speed error at 1.2–2.0 s fell from about 1.3 to at most 0.058 km/h. A test detects off-beat orders. Position discrepancies increased on two scripts and remain open | `compare.md` |
| Four tests: police, distances, legs, data (2027-01-01) | **data, legs**: since 0.1.9 the needles of the instruments are drawn; the Python parsers leave them out (so does `check dump` now), and in the open Buggy a needle counted as the side of the car (`Car::pierce`). **police**: the check knew one police car and the old rules; now up to three by the game's rules, until an escape: 48 of 48 reached. **distances**: the horn is no longer put on a beat (the sirens of the original answer at the written time), new baselines. Tests `a_needle_is_no_side_of_the_car`, `check_both.py` | `compare.md`, `tasks/driving.md` |
| Signed forward speed can be compared with `both.py --forward` (2026-12-30) | A synthetic reverse record checks the sign and excludes sideways and vertical motion. The original physics log confirms the clutch opens for a beat on direction changes. With held controls scheduled on the original plan's beats, the maximum signed speed difference on `plate_straight` is 3.60 km/h. The residual remains open | `compare.md`, `physics.md` |
| Ram: charge, throw, braking after a miss | program and measured | `WORLD.md`, "The ram" |
| Driving up the ramp truck and jumping off it | the deck from its mesh; the blow after the game's law | `WORLD.md` |


## Damage and things on the street

| What | How it is known | Document |
|---|---|---|
| Glass of a car that bursts: at the third stage of cracks the game's four effects of `EParticleEvent_glassSmash` at the marker of that panel, with the game's sound; also the traffic's cars | program, files; a test goes through all 150 cars; not compared side by side | `WORLD.md`, "Glass" |
| `both.py` compares only the damage taken during a script (2026-12-31) | `GameVehicleResource.resetDamage` (0x6518E0, 0x8D7020) zeroes physicsCar +0x11C8, read in the program. `D.put` repaired before the car was put against the wall, so kept runs began with 0.005 to 0.020. The repair now also comes right before the first order, and a damaged start is printed and subtracted: on `blow --again` the end differs by 0.002 instead of 0.022. The repair was not run in the game yet | `compare.md` |
| Pushing a car costs health only in the first blows, 1.15 is for cars and 1.0 for walls (2027-01-01). | measured: 0.1727 in the first steps, then nothing in 1.3 s of pressing | `tasks/crash.md` |
| How much a blow does, which parts take it, when they come loose and fall off, three states of cracks in the glass | program, one blow measured | `WORLD.md`, "Damage" |
| Dented shapes, hinges and bodies of the parts; the sheet of dents and scratches | files | `WORLD.md`, "Damage" |
| Bollards, bins, lamp posts, shelters, hydrants fall over and break into the game's own 335 pieces | files | `WORLD.md`, "Things that fall over" |
| They cost the car neither life nor speed | measured | `compare.md`, "Things on the street" |
| They stand again when the game would have forgotten their square (the 18 nearest are kept) | program | `WORLD.md` |
| In a blow a car is 1.7329255 times as heavy as its mass in the handling data, its turning inertia stays (0x8AE650) | program and measured 2026-12-30: 48 starts off the metal ramp from the game's own state, 0.3 to 0.9 m apart after 1.5 s, none stopped by the ramp (5 before the edge was repaired) | `compare.md`, "Off the metal ramp" |
| Pressing against a wall with the gas costs no health; a blow counts the push of the solver divided by the mass (0x89EA90) | measured 2026-12-30: 10 s of pressing cost nothing in both; at 48 km/h into a wall 0.027 in the game, at 50 km/h 0.033 in ours | `check pressure`, `pressure.play`, `blow.play` |
| Things that stand in the street and cannot be knocked over are solid: metal ramps, steps, containers, signs (3881 of them, block `JNR!`), and posts are round posts, not flat walls | measured 2026-12-30 on the metal ramp at (-2509, -286): height at most 0.31 m apart, the game's own two drives 0.46 | `FORMATS.md`, "Collisions" |
| The bumps of dirt, sand and grass (0x8ABD00) | measured 2026-12-30: 558 contacts of wheels, at most 6 mm apart, the bumps up to 71 mm; four drives on dirt (`plays/dirt_*`) at most 1.2 km/h and 0.57 m apart after 3 s. Which road the user meant is not known | `physics.md` |
| How many people by the place: the game's own table of 32 x 32 densities times the area of the pavement near | program and measured 2026-12-30 at 11 places: pavement the same to 1 m², people within 2 at nine of them, 33 to 205 | `WORLD.md`, "Traffic and people" |
| People keep apart on the pavement | measured 2026-12-30: in the game 2 pairs below 0.6 m among 1950 people seen, both passing each other head-on; ours 0 among 5948 (586 before). How ours give way is our own | `WORLD.md` |
| People are moved only aside by the player's car, never carried ahead with the bumper (2026-12-30, Timmy's finding) | program (0x57A3D0, `WORLD.md`) and ours: `check roads`, "bumper", 0 m carried at 1 to 40 m/s | `people.rs`, `Crowd::step` |
| New people come in every 1.5 s, at most one at each open end of pavement (2026-12-30, Timmy's finding) | program (0x55E960, 0x56BB10) and the 1.5 s measured; ours not beside the game | `people.rs`, `Crowd::add` |
| Shift at the street rises on the way back too, and stays 3 m above the ground (0x7B61B0) | measured 2026-12-30 (`pair.py shift shift-back`) and read; what is left: `TODO.md`, 1.1 | `compare.md` |
| Shift at the street: the eye goes under decks (0x7B56C0, 0x7B5350: a ball of 1 m, not a line) | measured 2026-12-30 at five decks: height 0.01 to 0.02 m apart on the average at four of them (2.5 m and at most 6.3 m before, at the lowest one), 0.33 m at the fifth; `check decks` | `compare.md`, "Under decks" |
| The eye of Shift: how fast its rings turn, their sizes and brightness at each height; the turning ring of the interface (`zap_reticule`) | rings recorded in the running game 2026-12-30: 0.1 rad/s in both (the game at 60 pictures a second), the change of the height at most 0.0006 of the way apart; the ring of the interface from its file, not recorded | `WORLD.md`, "Shift" |

## Cameras

| What | How it is known | Document |
|---|---|---|
| Behind the car, bonnet, bumper, the driver's eyes: place, angle of view, sway, lean, blows | measured | `compare.md`, "The cameras as tests" |
| From the driver's seat only the game's interior, with its dashboard, its own wheel and needles for speed and revolutions (2027-01-01; before, the outer shape covered it) | files, others saw it in the running game | `tasks/cameras.md` |
| Thrill Cam, the upgrade of the garage: places beside the road, lens, cuts, another choice in the air (2027-01-01) | read in the program, seen in a drive without a window; **not compared with the running game** | `tasks/cameras.md` |
| Looking aside and back with the stick and the mouse | measured (stick and mouse, 2026-12-30) | `CONTROLS.md` |
| Camera of the boost and of the ram | measured | `WORLD.md` |
| Camera of Shift: heights, distance, angle of view, turning, leaning, swinging | measured | `compare.md` |

## Shift

| What | How it is known | Document |
|---|---|---|
| At the street the middle keeps 3 m inside of the outline of the roads, and the eye goes round the corners of houses | program and measured 2026-12-30: backwards past houses at most 1.9 m apart, 43 before | `compare.md`, "Shift" |
| The five heights (one is shut in the single game), speeds, time at 0.2 | files and measured | `WORLD.md`, "Shift" |
| Which car is chosen, and how it gets faster when it is taken | files, program | `WORLD.md`, "Shift" |
| The ring, the red sign, the card of the car with the turning model, the rings over the picture, the net of streets at the top | files, compared with the running game at three places | `WORLD.md`, "Shift" |
| Its sounds: up, down, hum, wind | files | `WORLD.md`, "Shift" |

## Things on the street

| What | How it is known | Document |
|---|---|---|
| What each thing throws after a light, a middling and a hard blow, and how the bits fly and look | files and program | `FORMATS.md`, "What a thing throws", "How a bit flies" |
| How heavy each thing is for that | files and program | the same chapter |

## Traffic, people, police

| What | How it is known | Document |
|---|---|---|
| The People slider ends at 100%; the density is capped at 1 after multiplication (2026-12-30) | program, Timmy’s reading of 0x55E160/0x55E1A0 and 0x55E960; unit tests cover the cap and optional range, `check crowd` passes at the default. The optional “More people” switch is off by default. No new moving comparison | `WORLD.md`, “Beyond the original” |
| Roads, lanes, crossings, pavements: 1695 roads, 8014 stretches of lane | files, compared with the memory of the running game | `FORMATS.md`, "Roads for traffic" |
| As many cars as in the game, its models for each road, its speed on each road | program, files | `WORLD.md`, "Traffic and people" |
| Braking for a player who stands in the lane; driving on after a hit | measured | `WORLD.md`, "Traffic and people" |
| The player's horn (H, left stick pressed); siren and lamps of police cars, fire engines and ambulances on the same key, only lamps on the tow truck; the rhythm of the lamps; the siren goes on in a car left through Shift | measured in the running game | `WORLD.md`, "Horn and siren" |
| When drivers use the horn, how often and how long | program | `WORLD.md`, "Sound" |
| 73 people with their faces, clothes and skeletons, the game's walks, sprint and eight jumps aside | files | `WORLD.md`, "Traffic and people" |
| Police: what starts a chase, how many cars, where new ones come from, when it ends ; since 2026-12-31 also the program's caught after 3 + 10 s, escape counted after 10 s, new cars only in the first 120 s and faster when more are missing, a patrol car close by first, lost beyond 400 m for 3 s (the rest: `TODO.md` 1.5) | files, read in the program, unit tests | `WORLD.md`, "Police" |
| **Ours:** how the cars keep their distance, change lanes and pass crossings; how patrol cars find their way, steer and ram | ours | `WORLD.md` |

## Interface

| What | How it is known | Document |
|---|---|---|
| The small map fades in over 20 frames when it appears, its key over 7.5 | files (scene `minimap_show`); not compared side by side | `WORLD.md`, "The map" |
| Pause in free driving, with "Menu: Original" (a switch of its own, not the Mode; all other pages in the look of the game's list of keys, with every setting of ours). The PC page, layout, button animation and quit confirmation, by Timmy (the user's ChatGPT), 2026-12-31 | files; the way in, the rows and the confirmation measured beside the running game: same places and the same time within a picture. Sound, mouse and pad not compared | `tasks/interface.md` |
| In missions, activities and dares the menus show only what the original shows there. Modern has "Start again" and "Leave"; Esc opens the menu instead of leaving, 2027-01-01 | files; `menu_mission.play` | `tasks/menu.md` |
| Modern instruments for activities and the story: board, countdown, cards for won and lost, line of the task, lost mission, 2027-01-01 | ours; `duty.play` | `tasks/interface.md` |
| Scripts of mods have an interface: panels, texts, bars, pictures, buttons and menus with keyboard, mouse and pad, 2027-01-01 | ours; `ui_script.play`; a real pad not tried | `SDK.md` |
| Mods can show every page of the game's own interface (330, read from the player's files), run its scenes, change its texts and use its objects as buttons, 2027-01-02 | files; `pages::tests`, `ui_pages.play`; not in a window, no real pad | `SDK.md`, "The game's own pages" |
| "Menu: Original" from the start: film of Ubisoft and Reflections, legal screen, loading screen, main menu, map of the pause menu, signs of 50 activities, 80 dares and the challenges on the maps and in Shift, sounds of the map, 2027-01-01 | files; places of rows, signs and streets laid over photos of the running game; `check_intro.py` in the real window. Not compared by ear, not tried with a pad | `tasks/interface.md` |
| Modern menu in the style of the game (name, climbing titles with two yellow lines, capitals, a bar that runs to the chosen row, keys drawn as keys), its loading screen, and the screen of the installation at the very first start, 2027-01-01 | pictures in 4:3, 16:9, 21:9 and four languages; `check_first_start.py`; not compared 1:1: the PC has no such page | `tasks/interface.md` |
| Installation with questions in two steps, loading that moves evenly with a true bar, the start, film and song of the original in the Modern menu too, panes of glass, sharper films and menu pictures with the game's own as a fallback, 2027-01-01 | `check_first_start.py`, `check_intro.py`, `check_window.py`; tests in `install.rs`, `ahead.rs`, `sharp.rs`, `menu.rs`; the sharper pictures are not 1:1, by choice | `tasks/interface.md` |
| Dev menu of the makers, right Alt, in Modern and Original; "Beyond the original", off by default, 2027-01-01 | files: pages out of the player's script; Original laid beside the user's picture; `check_dev_menu.py`, tests in `menu/dev.rs`; entries pressed in the engine: the calm driver went 239 m without damage, traffic and people to 0, damage 0 against 0.05, 3 and 25 chasers, a cutscene played; not tried by the user or with a real pad | `tasks/menu.md` |
| No white window at the start (the user, 2027-01-01: "mam teraz biały ekran", "zrób jakiś statczyczny obraz drivera i napis na cały ekran starting"): the car of the pause menu and STARTING stand in it about 0.05 s after it appears, until the card draws. It was white for 0.2 to 0.6 s while the files of the garage were read | ours, `scenes/starting.rs`; the car is read from the player's files. Measured by reading the window on the screen; Windows only, elsewhere as before | `tasks/menu.md` |
| Logs and crashes: what is written down can be chosen, one log goes to the author after a yes, after a crash the drive goes on from the same place (2027-01-01) | `check_safe.py`, `check_telemetry.py`, unit tests of `after.rs`; the question right after a mistake not tried | `after.rs`, `telemetry.md` |
| Speed, badges, state of the car, boost bar, HINT: the game's own scenes with their animations | files | `FORMATS.md`, "Interface" |
| HINT shines at the beginning of a chase and every 180 s, with its sound and the game's hint | read in the scripts and the page, a test of ours and pictures; not measured in the running game | `WORLD.md`, "Hints" |
| A hint is shown as long as its key is held, folds up by the same scene backwards, its two sounds of closing | read in the scripts and the page, a test of ours; not measured in the running game | `WORLD.md`, "Hints" |
| The small map: the game's own model of the streets, its camera, how it unfolds | files and measured at one place | `WORLD.md`, "Tokens, garages, money, the map" |
| Cutscenes: the cameras, their cuts and shaking, and the cars with pedals, gears and sirens, as `take scene:66` in a film. The cameras are measured beside the running game on 11 scenes (`compare/scenes.py`); cars that drive by themselves there do so with the game's own driver (scenes 60, 65, 66: 0.1 to 1.1 m from the game's; scene 39 is not right yet); faces and sounds are missing | files and program | `FORMATS.md`, "Cutscenes"; `film.md` |
| The Bink films over the cutscenes (46 scenes), with alpha, music and the voices of the game's language. Which film, when and which sound track come from the files and the program; the right picture and sound measured against the files, not beside the running game | files and program | `FORMATS.md`, "Cutscenes"; `film.md` |
| The things of the cutscenes: 376 of 377 in 46 scenes, 17 of them break. Models, places, when they break and how fast they are hit come from the files and the program; how the pieces fly is ours. Checked by numbers on all scenes and looked at in six, not compared with the running game | files and program | `FORMATS.md`, "Cutscenes"; `film.md` |
| The people of the cutscenes: who sits in which car and stands where, their models, skeletons and the 236 animations of the scenes, going over to the ordinary sitting within 0.2 s. All 88 scenes are read by a test; five scenes looked at, not compared with the running game. | files and program | `FORMATS.md`, "Cutscenes" |
| The ravens of the cutscenes (50 in 12 scenes) and the 5 camera changes that blend. Model, skeleton, clips, which clip follows which, when they fly off and how fast come from the files and the program; only the lots are ours. Tested by numbers on all scenes, looked at in six, not compared with the running game | files and program | `FORMATS.md`, "Cutscenes" and "Animations" |
| The game's letters, digits, words and plates | files | `FORMATS.md` |
| The game's keys and pad buttons, read from the player's own files | files | `CONTROLS.md` |

## Money, garages, tokens

| What | How it is known | Document |
|---|---|---|
| 130 film tokens and 10 garages at their places, prices, which cars each garage sells | files | `WORLD.md`, "Tokens, garages, money, the map" |
| Signs of the tokens over the street and on the map, the panel with its bar, the 13 titles | files and program | `WORLD.md`, the same chapter |
| The sign's second layer: smears, blue splashes, specks; clear when nearer than 4.5 m | files (material and mesh), its movement and the clearness measured in the running game 2026-12-30; the look compared side by side, not by numbers | `WORLD.md`, the same chapter |
| Money for drifts, jumps, overtaking, near misses, boost, turns and rolls | program | `WORLD.md`, the same chapter |
| What the garages pay: 100 a minute a garage, 150 a full tenth of the cars owned, 75 below, every 20 s, nothing in a chase (2026-12-31, without the upgrade and the 45 minutes) | program, not measured | `WORLD.md`, "What the garages pay in the game" |
| Garages: blue ring, repair, entry from the road and from Shift, purchase, the original pages, sounds, quieter songs, 20 exits with the barrier, 2027-01-01. Left: `tasks/money.md` | files, program; not measured beside the game | `tasks/money.md` |

## Sound and music

| What | How it is known | Document |
|---|---|---|
| Engine and exhaust of 150 cars, 19 of them out of grains | files, the game's own rules | `WORLD.md`, "Sound and music" |
| Tyres, springs, hits, scraping, horns, voices of people, the parts of the city, menu | files | `WORLD.md` |
| 76 songs of free driving with artist and title | files | `WORLD.md` |

## Missions

| What | How it is known | Document |
|---|---|---|
| All 80 dares, run by the game's own scripts: 402 and 105 won and lost with our physics, 306 won on landing, 401 won passing traffic on a test strip. Begun by masterpasta2009 (pull request 13) | tests without a window; **not compared with the running game** | `tasks/story.md` |
| Tractor units pull a trailer, tow trucks tow a car, in the traffic and for the player; driving under a trailer pays (2027-01-01) | rules read in the program, tests in `trailer.rs`, `towing.rs`, `stunts.rs`; how the two cars pull at each other is **ours** | `WORLD.md`, "Trailers and towing" |
| "Play game" in both menus: free play, a new game, New Game+ (the last one is ours); the old progress is kept in a file | `check_play.py` in the real window | `tasks/menu.md` |
| Settings in `config/`, progress in `save/`; files of older versions move in at the start (ours) | tests in `data.rs`, `check_update.py` and all checks in the window | `engine.md` |
| Shorter loading: 8.8 -> 4.5 s with empty caches, 3.0 -> 2.1 s usually, pictures of the cars 13 -> 5 s (ours) | old and new in turns on an RX 9070, pictures compared | `engine.md` |
| The game's panel of a dare (task, bar, clock), the question after a loss with its key, the screen of a won dare, OBJECTIVE, their sounds; won dares marked in the menu, 2027-01-01 | files and program; compared by eye with pictures of dare 402 in the running game; `hud::dare`, `missions::tests`, `dare_lost.play`, `dare_won.play`. The speed of the running text is not measured | `tasks/story.md` |
| The panel before a dare, also from Shift; what a dare needs; the disc on the road; marked cars and arrows beside trailers; the reward 2 s after a win; blows on a towed car, 2027-01-01 | the game's files and program, tests, pictures; **not compared with the running game** | `tasks/story.md` |
| The force of a hit, for dares, the police and money: the whole impulse, 1.73 times what ours said before, 2027-01-01 | one wall **measured** (original 9,953 to 12,680 N·s, ours 10,776), `blow_force.play`; for hits with cars read in the program, not measured | `tasks/story.md` |
| Switches for the start: `--skip-intros`, `--go`, `--car`, `--at`, `--dare`, `--window`, `--fullscreen`, `--mute`, `--help`, 2027-01-01 | ours; `flags.rs`, `check_intro.py`; `--at` and `--fullscreen` not tried in a real window | `engine.md` |
| Dares stand in the city and begin there with Focus; the yellow column at a place to go to (only with `--beacon` so far) | the game's models and scripts, tests, pictures by day and night; **not compared with the running game** | `tasks/story.md` |
| The yellow gate of a checkpoint: gate, column, number, sign on the map, sound | the game's models and scripts, `Driver.exe`; **not compared with the running game** | `tasks/story.md` |
| The first two missions of the story with their films, other cars that drive, a retry and saving; the nine checkpoint activities from their blue signs, 2027-01-01. Begun by Codex | the game's scripts, `missions::campaign`, `missions::trial`, `story.play`, pictures; **not played in the window, not compared with the running game** | `tasks/story.md` |
| The locked districts of the story: pink barriers, the way back at the edge, traffic, Shift, maps and signs only in the open part; free driving is always the whole city, 2027-01-01 | the game's files and program; `locks`, `story_edge.play`, pictures; **not compared with the running game** | `tasks/story.md` |
| The third mission of the story, the alley with Jericho behind, 2027-01-01 | the game's scripts and program; `missions::campaign`, `story_alley.play`, pictures; **not compared with the running game** | `tasks/story.md` |
| A mission's own weather, no willpower in the prologue, light trails of the cars it is about, their signs with the distance and their arrow on the map, 2027-01-02 | the game's scripts and program; `story_jericho.play`, `story_weather.play`, pictures; **not compared with the running game** | `tasks/story.md` |
| A list of every texture of the game and sheets to look through them, 2027-01-01 | `rebase/ui/textures.py`: 2831 pictures in 31 files | `FORMATS.md` |
| A car on its roof comes back on its wheels by itself, 2027-01-01 | read in the program and the scripts, `righting`, `righted.play`; compared with the running game 2027-01-02 (`both.py righted righted_slide`): 1 s to black and 1 s back the same, on its side it begins after 1.07 s (ours 1.03). On the roof the game begins after 1.3 to 2.0 s, ours after 1.0: its car rocks longer before it counts as still. Sliding at speed **not measured yet** | `tasks/story.md` |

## Read, but not in the engine

| What | State | Document |
|---|---|---|
| All 1598 scripts, readable again; 9996 of 10 006 functions give the same bytecode when compiled again | tools | `missions.md` |
| The first mission runs to its end on stand-ins, without the engine | tools | `missions.md` |
| The save `autosave.dat` | read only | `FORMATS.md`, "The save" |
| Texts and subtitles in all languages | subtitles not used yet | `FORMATS.md` |
| Names for functions and fields of `Driver.exe` | `../rebase/code/names.txt` | `code.md` |
| One script played in the original and in ours, differences printed (`both.py`): situations put back, times of sounds, sirens, police and Shift, faster clock, start in 28 s instead of 46 s. Traffic does not repeat | tools, measured 2026-12-29 | `compare.md`, "One script in both" |
| Recorders of the running game (functions, Lua calls, who writes a field), a state with proof for names, one table of distances, a flat plate 1000 m above the city in both | tools, tried in the running game 2026-12-30 | `code.md`, "Recording calls"; `compare.md` |

## Releases and other finished things

- **An APK for Android, 2026-12-31**: the engine as an app with the game's files inside, for the owner of the copy only: fingers, sound, home and back, a question after a crash with the log to share. Tried only on the virtual phone with Android 16: 60 fps there says nothing about a real one (`SYSTEMS.md`, "ReDSF as an app for Android")
- **Bug: the program crashed when switched to night** (GitHub issue 5, Radeon RX 6800S): the reporter wrote on 2026-12-30 that it works in 0.1.4 and 0.1.5. So the guard of 0.1.4 (a shader read data ahead) was enough. The issue was closed on 2026-12-30
- **Release 0.2.1 alpha**, 2027-01-02, from 068b5de: Windows x64 (first start and three plays with the packed program passed), Windows ARM64 (never started), Linux x64 (built in Docker, 503 tests passed, not started with the game). The rest of the tests was cut short at the user's word. Left red: `data`, `distances`, `crowd` (each was red in runs before this one), `safe options` (the check of a lost card waits at the main menu, which it does not know), `roads` ("something is wrong"; the traffic's numbers are as on 2027-01-01, the cause was not looked for), `bridge and MCP` (failed under load, not repeated), `played without a card` and `parts` (over 180 s, not repeated as a whole)
- **Release 0.2.0 alpha**, published on 2027-01-01 as the latest, from fe3fa6c: Windows x64 (first start, window tests and plays with the packed program passed), Linux x64 (434 unit tests in Docker, not started with the game), Windows ARM64 (never started). Since then every release is an alpha or a beta until everything works. Discord not told yet
- **Release 0.1.9**, published on 2027-01-01 as the latest, from 4f39040, Windows x64 (the packed program passed first start, window and safe options) and Linux x64, both built here; Linux without its tests, at the user's wish. No files for ARM64. All groups of `test.py`: 47 good, 3 measured; `window` and `safe options` failed only under load. Left red: `police` (31 of 48, as in 0.1.8), `distances` (13 of 21 plays worse than saved), and new since 0.1.8 `legs` (Buggy 293, the head 2.7 cm over the roof) and `data` (11 cars have 1 or 2 materials more than the second reader finds), causes not looked for. On Discord the same day at the user's wish: `#download`, `#faq`, findings, `#welcome`, `#updates`, `#whats-new-ai`; not `#announcements`
- **Release 0.1.8**, published on 2027-01-01 as the latest, from 2a42b9e, Windows x64 (the packed program passed the first start) and Linux x64, both built here; Linux without its tests, at the user's wish. No files for ARM64. Tests before it: 326 of the library, 28 of the program, all groups of `test.py`; left red: `police` (31 of 48, as in 0.1.7) and `distances` (`tasks/tools.md`)
- **Release 0.1.7** published on 2026-12-31 as the latest, from daa7d31, all three files built here: Windows x64 (the packed program passed the first start and the crash test), Windows ARM64 (never started) and Linux x64 (Ubuntu 22.04 in Docker; 249 tests, a picture on lavapipe). No Linux ARM64. `check police` and `distances` fail, police named in the notes. Not announced on Discord
- **Pull requests 9 and 12** closed on 2026-12-31 without a merge: what was good is in 0.1.7, with Lewis Vigus and naymapl named in the commit, the notes and the README
- **Release 0.1.6** published on 2026-12-30 as the latest, all four systems, from 6182c03 (run 52767021789; Windows x64 built here): people, blows, ramps, Shift, "Beyond the original". Not tried on Linux, ARM64 or an NVIDIA card. Not announced in `#announcements`
- **Release 0.1.5** published on 2026-12-29 as the latest, all four systems (run 52618064364 from bd6740a; Windows x64 built here from the commit after it, which only changes the build script and documents): horn and sirens, hints, glass, people, props and films in cutscenes, scripts of mods. `rust shift` still fails, `kerb` is still worse than its saved numbers
- **Release 0.1.4** published on 2026-12-29 as the latest, from ce81a0e, all four systems (run 52554117850): updater, guard against the crash at night (not proven), film engine. `rust shift` still fails, named in the notes. The shaders are no longer compiled on a Mac but on Windows with the Vulkan SDK (the user). The README has players first, developers below (the user). Not announced in `#announcements`
- **Release 0.1.3** published on 2026-12-29 as the latest, from 49c8509, all four systems (run 52489872222): pull request 4 written anew, cars of mods, repair for GeForce (not proven). `rust shift` still fails, named in the notes. Not announced in `#announcements`
- **Release 0.1.2 r1** published on 2026-12-28 as the latest, from 6c5f6f5, all four systems (run 52395658433), notes with what does not work, `rust shift` failing named in them. Not announced in `#announcements`
- **Two posts for Reddit** (the user, 2026-12-29), done by the user; the drafts left the repository on 2026-12-31 and are in the git history
- **A film with the new things, recorded, cut and put on YouTube** (the user, 2026-12-28): `ReDSF-news-2.mp4` (71 s, plan `rebase/film/plans/news.py`), text in `engine/films/ReDSF-news-youtube.txt`. Done by the user (said on 2026-12-29); the link is not written down here. The songs of the films after it: `film.md`
- **Tidying of 2026-12-31**: short rules, small skills, the plan as a list with a file for each task, Clippy without errors, scripts of mods no longer overflow the stack in a debug build (`auto-dispatch` of wasmi), `dev.py` on Linux, unused parts of `rebase/lib/worldlod` gone (`check_data.py 1`: the same before and after, 0 different)
- **Faster builds, 2026-12-31**: a changed line of the engine is built in 9 s instead of 29 (`incremental`, not in programs that are given away), and `cargo check` finds mistakes in 1.3 s. Same results in all 21 scripts of `try.py`. What else was looked up: `tasks/project.md`, "Faster work"
- **Functions of the original without the original, 2026-12-31**: `alone.py` calls code of `Driver.exe` in a program of ours: 4748 of 4748 recorded answers of `contact.solve` to the last bit, with a copy of the game's memory also `car.step` and both contact functions (`code.md`)
- **Which script does it, 2026-12-31**: `first_lines` shows the lines of the game's Lua that an event starts; `find` and `first_calls` leave out other people's libraries; xob0t's names and notes are searched with ours (`code.md`)
- **Every draw of the original as a list and as a picture, 2026-12-31**: `draws.py` with apitrace (`compare.md`). Time Travel Debugging tells which instruction wrote a value: `travel.py` (`code.md`)

## How close

Measured on 2026-12-28 against the running game (`../rebase/compare/measured.json`, traps and details in `compare.md`):

| Compared with the clean game | How far apart |
|---|---|
| Picture, 24 places, 15 of them chosen by chance | mean difference per pixel 0.009 (median; 0 is the same, 1 is black against white), from 0.003 to 0.031 |
| Picture, all 19 moods, one street | 0.005 (median), from 0.002 to 0.008 |
| Picture of the consoles, 3 places | 0.007, 0.011 and 0.015 |
| Brightness of the whole picture, all of the above | at most 0.005 |
| Camera behind the car, driving and into a wall | 0.6 and 1.8 cm on average, at most 5 cm; looking back during a crash up to 53 cm |
| Cameras on the bonnet, the bumper and in the driver's eyes | 0.4 cm or less on average; the bumper camera up to 15 cm off while looking back |
| Camera of Shift, 4 flights | 0.4 to 2.3 m on average, at heights from 6 m to 3.5 km. Weakest at street height: 1 m on average and 4 m after turning |
| Road under the wheels, 47 789 points | none missing, height within 0.4 mm (median), 99 of 100 within 3.2 cm |
| Engine, 12 112 recorded beats | within 0.2 % in 99 of 100 |
| Turning of the car, the same recordings | 0.2 to 0.5 °/s (median), 90 of 100 within 2.7 °/s |
| 24 drives with the same keys, 3 cars | 0.6 m on the way (median), 1.5 m at the end (median), at most 9.9 m |

Editorial work only: engine camera and render directions (64 samples, 270-degree shutter) added to the 30-second TikTok shot list (weather replaces the garage and car showcase) in film.md. No new gameplay measurements or recording.

Switch Sides was edited and exported through dsf-resolve. Verified 1140 frames at 60 fps, 1080 x 1920, 19 seconds. See film.md.

Long Way Home screenplay and keyframes prepared. The seven intervals total 40 seconds. Rendered 24 scenery screenshots at 3840 x 2160 and 2160 x 3840. No full movie export.

Six additional 4K driving shots verified. All 30 images have full-resolution PNG and JPEG copies.

Long Way Home exported 2026-12-30 (ChatGPT began, Claude ended), rejected by the user, not published: seven shots, 2400 frames at 60 fps, 1080 x 1920, no black, frozen or silent place, -13.5 LUFS, peak -1.9 dB. See film.md.

- 2027-01-01. Local free play simulation in `src/local.rs`. `split_drive.play` checks two sets of inputs, contact, damage and one traffic clock (14/14).
- 2027-01-01. Left and right Vulkan views in scripted free play. `split_drive.play` 16/16. Checked a 960x540 still with both HUDs. The usual 17 picture comparisons passed, with 46 pixels differing in one snow scene under an additional exact comparison.
- 2027-01-01. Split screen in free play through Play game. Three scripts passed 40/40 checks, including independent SDL samples, a shared clock, pausing and leaving. No physical controllers or interactive windows tested.
- 2027-01-01. Windows dual display path, two scheduler and scale tests plus 12/12 off-screen display checks. No live window or GPU presentation test.
- 2027-01-01. Online manifest and bounded motion history in `src/online/`. Three release tests for mismatch, malformed input, delay, loss and reordering.
- 2027-01-01. Direct free play transport. Two test processes exchanged player and police poses. Loss, disorder, forged ownership and a one-byte mod change tested on loopback.
- 2027-01-01. Direct sessions in Game, numeric addresses, no discovery. Two headless ReDSF processes passed 12 checks directly and 12 through a relay delaying, dropping and reordering updates.
- 2027-01-01. OpenXR regression test for 41 structure layouts. Seven XR tests and 40 pretend frames with projection and HUD passed. No physical headset.

| Signs of activities on the small map only while they lie on the dial, as in the game (all of them waited on the rim in 0.2.0 alpha) | the game's scripts and the user's picture; test `activities_far_away_are_not_on_the_small_map` | `WORLD.md`, "The map" |
| Split screen and online free play merged; the card no longer stops with two views, nor after the start menu | `split_card.py`, plays `split_*`, `online.py`; no real pads, second screen, second computer or headset | `tasks/online.md` |
| Games on the local network are found and joined from the menu | `online.py --lan`, `cargo test lan::`; not between two computers | `tasks/online.md` |
| Pure Race and Sprint Race in split screen: the game's 34 courses, gates, cars, rounds; nobody is wrecked, no dares, activities and tokens in split screen, 2027-01-02 | `cargo test race::`, `the_courses_of_split_screen`, `split_race.play`, `split_righted.play`, pictures in both looks; **not compared with the running game** | `tasks/online.md` |
| Survival in split screen: two flee from the police, 3 courses of 10 stages, 2027-01-02 | the game's scripts; `survival::tests`, `split_survival.play`; how the chasers ram is a guess | `tasks/online.md` |
| The game's own pages in split screen; Tag and Trail Blazer, 2027-01-02 | the game's page and scripts; `split_tag.play`, `split_trail.play`, pictures; the speed of the car ahead and the look of the trails are guesses | `tasks/online.md` |
