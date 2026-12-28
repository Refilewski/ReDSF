# To do

The one plan for ReDSF (the user's wish, 2026-12-28). What there is and how it works stays in the README and the file of each subject; **what is still to be done stands only here.**

- `[ ]` to do, `[~]` begun, `[x]` written and tested, but not judged by the user. A point leaves the list when the user has judged it good; when not, the user's words go beside it.
- Work goes wave by wave, from the top. The user may move anything; the order inside waves 1 to 7 is Claude's proposal of 2026-12-28.
- New wishes go to "New wishes" at once, in the user's words, and are put into a wave later.
- After every task: this file first, then the document of the subject.

| Wave | What | State |
|---|---|---|
| 0 | The user drives and judges | **now** |
| 1 | What is left of the ten points | next |
| 2 | Driving and cameras 1:1 | |
| 3 | Small things everybody sees | |
| 4 | A city that lives, the interface | |
| 5 | Missions and the story | |
| 6 | Cars of one's own, Forza, Blender | |
| 7 | Online | |
| any time | Picture, systems, tools | |

## New wishes

- [~] **A film with the new things, recorded, cut and put on YouTube** (the user, 2026-12-28): `ReDSF-news-2.mp4` is ready (71 s, plan `rebase/film/plans/news.py`), text in `engine/films/ReDSF-news-youtube.txt`. The user likes it ("zajebisty film") and uploads it. Left: the link into `README.md` and `rebase/film/README.md`. The songs of the films after it: `rebase/film/README.md`
- [~] **Anonymous telemetry to Discord after a yes on the first screen, and crash logs** (the user, 2026-12-28). Written, tested and on (`#reports`, worker `redsf-reports`), not judged. Left: a question in `docs/faq.md` with the next release. How: `rebase/telemetry/README.md`
- [~] **A Discord server for ReDSF** (the user, 2026-12-28). Made: roles, channels, tags, the first batch of findings and the list of missing pictures of the interface (`docs/discord.md`, `tools/redsf_bot.py`). The bot's MCP is `@discord-mcp/cli` 0.34.1 in `C:\discord-mcp` (the user: it stays there, never delete it). Also there: example posts, 56 pictures of the interface, the icon, `#donate`, the welcome screen, the onboarding, the news channels (the user switched "Community" on). The welcome and the rules are posted, the invite stands in `README.md`, `#faq` comes from `docs/faq.md`, `#download` from the latest release. Left: the user puts the invite under the film on YouTube. Later: GitHub's releases into `#updates`, the forums joined with a ReDSF website as on FH2Mods
- [ ] **A small local model as a helper** (the user, 2026-12-28: it may be weak, it must not spoil the work). Put aside: "not now" (the user, 2026-12-28), begin only when the user asks. The proposal: gpt-oss-20b (about 13 GB) in Ollama, on the processor first, because full load on the card once upset the driver. It only reads and answers: no writing to files, no git. First trial: names for functions into a separate file like `rebase/code/guesses.txt`, scored on functions whose names are already checked in `names.txt`; kept only if it is wrong no more often than the Haiku agents (about one in five)
- [~] **The interface 1:1 with the game, its animations too** (the user, 2026-12-28: "Dokładny obraz to ui 1:1 z animacjami i wszystkim takim samym", the exact picture is the UI 1:1 with animations and everything the same). Read from the game's files, not drawn again by hand; this replaces our own drawings of instruments, maps, Shift and menus
  How: `rebase/FORMATS.md`, "Interface"; reader and pattern `rebase/ui/`, player `rebase/engine/src/scenes.rs`. In this order:
  - [x] Reading all six packages; the speed, the state of the car, the badges and the boost with its flash are the game's scenes (2026-12-28, not judged)
  - [ ] HINT and its key, the frame of the minimap with its flashes (`minimap_show`, `minimap_flash_*`)
  - [x] Shift: the ring in the middle, the red sign, the panel of a car; the camera turns, leans and swings as in the game, follows the car that was left (2026-12-28, not judged)
  - [x] Compared with the running game at three places (2026-12-28, not judged): heights, overlay, zoom keys, the minimap's streets from the game's own model, the unfolding map, the car on the card with the hole for it in the overlay
  - [ ] Still different from the game in Shift: the sign over the own car stands too high; no signs of activities, dares and challenges on the maps (ask the user: only when they can be played?); the sea from high up; the camera at the street behind obstacles. Not looked at yet: the car on the card for cars of the traffic, in Modern and at night
  - [ ] Shift, the rest: ZOOM IN/OUT with the player's own key (`zap_controls_*`), the map on the way up and down (`minimap_to_zap_*`), the triangle on the ground (`iZapTriangle`)
  - [ ] Money, tokens, challenges, LOSE THE COPS (`mission_*`, `dare_*`, `prompt_*`)
  - [ ] The pause menu and the main menu (`Pause`/`PauseMenu`, `Main`/`Main Menu`) **only in Original and Console. Modern keeps our new menu, the user likes it** (2026-12-28: "A Nowy Styl menu pauzy zostaw do modern tbh podoba mi się")
  - [ ] Left out by the reader: objects with a camera of their own (3D), tracks that change a picture or a text (1785), colours of single corners (channels 140-171), the grain over the menus

## Wave 0: the user drives and judges

- [ ] Go through the table "Waiting for the verdict" below and write down what the user says
- [x] Pictures of the real game: 54 of 2026-12-28 in `D:\Windows\Pictures\Screenshots\driver-reference` (only on the user's disk, never into the repository). Instruments, Tab map, chase, hint, radio, boost and Shift were redrawn after them (`rebase/engine/WORLD.md`, "The instruments after the game"); **the user judges them**. Still missing there: damaged cars from near
- [~] **Pull request 1: a Metal renderer for macOS** (github.com/Refilewski/ReDSF/pull/1, read on 2026-12-28, not merged, not answered). Good code in our style, beside Vulkan; merged with our main in a trial copy it builds on Windows after one easy conflict in `main.rs`. The unit tests of the library pass there on Windows (104, 2026-12-28); pictures were not compared. The three things that were missing are on the branch `pr-1-metal` (pushed on 2026-12-28, commit 175e266, main and the pull request merged): `gpu::about()` for Metal, `telemetry.txt` through `data::own`, `cargo check --features vulkan` in the job `shaders` of `build.yml`. The workflow runs on it: github.com/Refilewski/ReDSF/actions/runs/52321660443, result to be read (first look on 2026-12-28: nothing had run yet, the job `shaders` was waiting for a free Mac). Before the merge: that run good, `shots.py` (the light of the day is a new version of `light.comp`), and the author builds the branch on a Mac, because the workflow does not build the Metal part. To decide by the user: `keys.txt`, which the text of the pull request does not name, and a package for macOS (needs macOS 26, unsigned)
- [ ] **Release 0.1.2 r1** (the user chose the name, 2026-12-28): the program says `0.1.2-r1` since then, with telemetry, the Discord status and `--play`; tag `v0.1.2-r1`, title "ReDSF 0.1.2 r1". Published only when the user says so; `docs/faq.md` then has to say what is sent, `README.md` what is the newest
- [x] Release 0.1.2 (the user, 2026-12-28: "dobra wydaj release 0.1.2 i daj do latest releases"): published as the latest one, with the repaired crash, the ten points and the game's own interface. Its text says that the new things were not played for long

## Wave 1: what is left of the ten points (2026-12-28)

First versions of all ten are written: hints, speedometer, map, garages, mods, tokens, damage, picture, police, Shift and props. Details: `rebase/engine/WORLD.md`, `rebase/engine/MODS.md`.

- [x] Shift: the grey plate in the upper right corner from 6 km (it was a hole in the sea; the bright shards between the houses are gone too)
- [ ] Shift: the squares of the sea in Original from the top height (three kinds of water of different brightness meet in straight lines; on the user's picture `shift-farest.png` the game shows none)
- [x] Shift, after the pictures: the car in the lower right corner, the net of streets with a red drop at the top height; the green pulse was a ring of the overlay (2026-12-28, not judged)
- [ ] Signs of activities, challenges and dares in Shift and on the map: blue to do, white done. Their 166 places are in the game's scripts (`progression/data/`). Only when they can be played
- [ ] The full map in the pause menu with legend and filters (`map.png`, `pause-map.png`), dirt roads brown on the maps, the slanted panel with the points of a chase (`boost.png`), the garage's shop with upgrades (`garage-*.png`), statistics, the look of the menus
- [ ] **A crash when a scene of `--play` ends** (seen twice on 2026-12-28, not each time): the engine ends with 0xC0000374 (broken heap) after the film is written whole. Not proven: the window calls `gpu().shut()` when it goes (`win.rs`), a run without a window never does. Look whether the window can end so too
- [ ] Shift in Modern by day and in the afternoon: sunny walls burn out white from above; at sunset it is right (2026-12-28, seen while filming)
- [ ] Shift: the trail of light on the own car; the steep street sutro_8l_north_01 tried again
- [ ] Damage: dents beside the real game; hanging bonnets, boots, doors and bumpers with the game's own springs and stops (ours are made up); the wheel after damage
- [ ] Props: a puddle round the hydrant, bits that break off, the real masses, sounds of the missing materials
- [ ] Police: barricades, helicopter, voices, felony that grows, speeding; what being caught costs
- [ ] Garages: their upgrades, money from driving well; tokens: the game's films and challenges behind them
- [ ] Mods: writing the game's textures out to be changed, an order chosen by the user, sounds, models
- [ ] Hints: a button on the pad
- [ ] Picture: glow of the city at night, signs that light the street more (hardly seen now), drops on glass, denser trees, waves from the car, light patterns under water

## Wave 2: driving and cameras 1:1

- [ ] Moving on along a wall with the throttle on: `contact.change` 0x894600 (`rebase/code/README.md`, "Next", 1; `rebase/compare/README.md`, "Next: driving")
- [ ] The rest of "Next: driving" in `rebase/compare/README.md`
- [ ] All cameras of the game 1:1 (details below)
- [ ] The driver's eyes and a mirror

## Wave 3: small things everybody sees

- [ ] Changing keys and pad buttons in our own menu; the speed of the mouse
- [ ] Very wide screens (21:9, 32:9) and where the instruments stand on them
- [ ] Own music from a folder (MP3, FLAC, OGG)
- [ ] Distance, height and angle of the cameras in the menu
- [ ] Horn (H), boot (Enter)
- [ ] The whole menu tried on a television; colour of the interface

## Wave 4: a city that lives, the interface

- [x] The game's own animations read (AGRA, `rebase/FORMATS.md`, "Animations"); people walk, run and stand with them (`rebase/engine/src/moves.rs`)
- [ ] The rest of the game's animations: people who jump aside, turn round, take fright at a horn; feet on slopes; Tanner steering hand over hand and looking back in reverse, blows from the side, passengers; birds; sitting people
- [ ] Horns, reverb, tunnels, voices, the game's model of wind; ambience by the game's own zones instead of the guessed ones (`beat` in `sound.rs`)
- [ ] The rest of the game's interface

## Wave 5: missions and the story

- [ ] An engine for the original missions (`rebase/missions/`; mission 1 runs to its end on stand-ins)
- [ ] Cutscenes, then the whole story
- [ ] With it: several saves and copies of them, difficulty, cars that are locked

## Wave 6: cars of one's own, Forza, Blender

- [ ] One standing car from Forza beside the same car of Driver (details below)
- [ ] A garage with names and order: plate, height, camber, tyres, colour of the lights, stickers, saving a look as a file
- [ ] Textures made in Blender for Modern (details below; the user: "later")

## Wave 7: online

- [ ] Only after missions and traffic; the list is in the table of LARecomp below

## Any time

- [ ] Testers with a GeForce, an Intel card, a real Linux, a Steam Deck, ARM64, a wheel, a Hall keyboard, an Xbox pad and a DualSense (`rebase/engine/SYSTEMS.md`, `rebase/engine/CONTROLS.md`)
- [ ] Picture: `rebase/engine/PICTURE.md`, "Still missing", then `rebase/engine/GRAPHICS.md`. Original and Console stay as they are
- [ ] Smoke of the tyres ends in a hard straight line in Original and Console (repaired in Modern)
- [ ] XeSS, NVIDIA Reflex, DLSS frame generation, FSR without Direct3D 12 for Linux
- [ ] A program that updates itself, with the way back to the version before
- [x] Discord status: the number came on 2026-12-28, the status says more (car, chase, Shift, photo, film, tokens, two buttons); not judged
- [ ] Android through GameNative and Winlator
- [ ] Tools for the game's code: `rebase/code/README.md`, "Next"
- [ ] The mod for the original game: its own next step is in `mod/STATUS.md`
- Put aside at the user's word: VR (`rebase/engine/SYSTEMS.md`, "VR"), only when the user asks again

Before any download: say what, from where, how big and under which licence, and wait for the user's yes. Long work on the graphics card only in small batches and after asking (it crashed the driver once).

# Details

## Waiting for the verdict

Written on 2026-12-27 and 28; more in `rebase/engine/WORLD.md` and `rebase/engine/PICTURE.md`.

| What | Try |
|---|---|
| Camera of the ram and the boost as in the game (2026-12-28) | hold Left Alt for a second and a half and let go: the camera comes close over the roof, then flies back; Left Ctrl at speed: further back, wider, trembling |
| Shift: camera and signs as in the game (2026-12-28) | Left Shift, then wait: the camera stays with the car; fly to the side with A, D or the mouse: it turns and leans; does it turn too fast with the mouse? The ring turns, the card slides in, no blue ring any more |
| The instruments are the game's own, with its movement (2026-12-28) | drive, hit a wall (the bar shakes and flashes), use the boost, go into Shift and back |
| **the list of 2026-12-28** (new) | speedometer: dark digits, the unlit ones faintly behind; Tab held: the map; the key above Tab: a hint; blue film tokens and garages (menu, Garages); mods (`rebase/engine/MODS.md`); dents; police: hit a patrol car, listen for the siren; Shift: the colours at every height, its sounds; a hydrant under the car; "Time passes" and Mist (weather page), signs at night |
| **the new order of the menu** (new) | is everything where you look for it; the first screen, Cars, Controls, the film editor; mouse and pad |
| **the new graphics menu** (new) | Mode, Quality, Advanced with Custom; **Resolution on the real screen**: Fullscreen in another resolution, Alt+Tab out and back, Borderless, Windowed, F11 |
| **keys, mouse, pad** (new) | the camera with the mouse without a click: speed, how soon it goes back; in Shift the mouse flies; the pad: steering, triggers, right stick, how it shakes |
| **People walk as in the game** (new) | the walk of men and women from near, how they run aside from the car, whether feet slide or sink on hills |
| **Tanner** (new) | he and the other drivers now sit in the cars in every style, also after Shift; before only in Modern |
| **Instruments after the pictures of the game** (new) | the map under Tab (a larger half disc), a chase (red on the map, LOSE THE COPS), the hint, the song, the orange bar while boosting, the money after it changed; in Shift: the ring, the card of the car, the light on the car, the burning edges in Original, the green pulse |
| **Shift** (new) | Left Shift up, fly with W S A D and the mouse, up and down or the wheel for the height, Left Shift takes the car when let go, Z back to the own one; from 6 m up to 3.5 km |
| **Modern, the user's list** (new) | motion blur at speed, "Colour grade" in Graphics, Custom, Advanced (five of them; is "Warm film" right as the default?), headlights in the air at night and in rain, sparks at a wall, smoke of a drift, people close up; `rebase/engine/PICTURE.md`, "2026-12-28, the user's list" |
| the square shadow from the film | gone? Drive in rain and storm and look at the road around the car |
| **speed** (new) | does anything vanish, blink or appear late: houses at corners, far cars and people, cars behind glass; is the jerk at a crash gone |
| walls and ramps | barriers of the motorway (they threw the car up), the entrance of the Golden Gate (an invisible wall, also in four other places), tunnel mouths, ramps and the ramp truck |
| other cars | dents, changing lanes and overtaking, lights at night, blows that no longer throw them through walls, the big crossing by the freeway |
| our car | the wheel after a hard front hit, indicators and their ticking, boost, the ram (Left Alt), state of the car |
| the city | traffic lights, things that fall over and their sounds, water from a hydrant, music, traffic, people |
| weather | snow and water that fall off while driving, snow that covers a standing car, blizzard, fog in the settings. Snow only changes the look and stays so (the user) |
| picture | Modern as a whole ("like a game from 2027"), real materials, FSR 4 and frame generation, "Best settings"; Original and Console with night, rain and snow; no yellow block in the sea beside a car on its side |
| the program | the menu with the mouse, levels of quality, the free camera, the photo mode, films (`rebase/film/README.md`). With which style should a new person start: now Modern |

## What LARecomp has and we have not

The user, 2026-12-28: "I want such features as they have, add to the to-do what we do not have yet". LARecomp is a recompilation of Midnight Club: Los Angeles; this is its own announcement, pasted by the user, nothing of it was tried or read as code. Written since then: textures from a folder and mods with switches (`rebase/engine/MODS.md`).

| | Already here | To do |
|---|---|---|
| Picture | Vulkan, rays for shadows, bounced light and reflections, HDR, FSR 4, FSR frame generation, sun shafts, Anti-Lag 2, DLSS and NRD (not checked on a GeForce), 50 to 200 % drawn size | XeSS, FSR 3.1 without Direct3D 12 for Linux, NVIDIA Reflex, DLSS frame generation; very wide screens (21:9, 32:9) and where the instruments stand on them; sizes down to 128x72 for fun; own textures from a folder, and writing the game's out to be changed (`hd.rs` already reads larger ones) |
| Speed | physics apart from the picture (the same at any fps), loading in 1.3 s | |
| Online | nothing | all of it, and only after missions and traffic: driving together, a server anybody can run, a list of servers, chat, friends, traffic that is the same for all, number plates with names, leaderboards, tournaments, checks for fair play |
| Cars | 150 cars, paint, body, damage | own garage with names and order, number plate, height, camber and place of the wheels, tyres, colour of the lights, stickers and carbon, saving and sharing a look as a file |
| Cameras | chase, bonnet, bumper, free, photo mode, film editor | a mirror, the driver's eyes with hands on the wheel, distance, height and angle of every camera in the menu ("All cameras of the game 1:1" below comes first) |
| Controls | the game's keys and the user's changes to them, mouse look, pads with rumble, triggers of DualSense and Xbox, wheels with force, gears by hand | changing keys and pad buttons in our own menu (now only in the original's); speed of the mouse; the whole menu tried on a television |
| Comfort | pause menu, km/h and mph, the game's music, a log, the status on Discord | several saves and copies of them (there is nothing to save before missions), colour of the interface as HEX, own music from a folder (MP3, FLAC, OGG), loading mods from a folder with order and switches, difficulty |
| Installing | finds the game by itself, one zip | a program that updates itself, with a copy of the settings and the way back to the version before; a list of mods to choose from; the same on Linux |

## Cars from Forza

**Cars from Forza, ported into the engine** (the user, 2026-12-28: "we do it"). Begin with driversf-forza (MIT): its converter `forza2dsf` puts Forza's cars into the original game; whole copy: `git show 11a3d25:rebase/lib/driversf-forza/<file>`. Everybody uses the files of their own copy of Forza: no model, texture or sound of it goes into the repository or a release. The source is Forza Horizon 2 for Xbox One (the user, 2026-12-28). `forza2dsf` and its parser know only the Xbox 360 files, so they help with the parts of a car and the materials, not with reading; the format comes from what the FH2 modding community knows. Proposal: the engine takes the cars directly, not through Driver's format, so that shape and materials stay whole. First step: one standing car (shape, paint, glass) beside the same car of Driver.
**How it is built (the user agreed on 2026-12-28; the work itself is for later):** no program of its own. In the menu, Cars, "Add cars from Forza": choose the folder with the unpacked files (remembered like the game's), tick cars or take all, a bar shows the progress while one can drive on, finished cars appear in the list. The work is done by a second copy of ReDSF in the background, as with the small pictures of the cars, so a mistake there does not stop the game.
Each car is one file in `cars/` beside the program, in a format of ours with the version of the importer (old ones are offered to be made again); deleting the file removes the car. Other sources, for example Blender, can write the same format later.
Order: the command alone first (`ReDSF --import-car`) with one car, then lamps, wheels, the cabin and driving, the menu only when the cars look right, damage last. The program does not unpack Forza's files, and the text for players has to say so.

## Textures from Blender

**Textures made in Blender, for Modern** (the user, 2026-12-28: "later"). An idea, not worked out: make or bake better surfaces (colour, roughness, relief) in Blender and use them only in Modern. Original and Console stay as they are. The user once saw no change from 4x textures, so try it first on what the chase camera sees: road, facades.

## All cameras of the game

**All cameras of the game 1:1** (the user, 2026-12-28: "for later"): every view of the car (chase, further chase, bonnet, bumper, the driver's eyes), looking left, right and back, the camera of the ram, jumps, hard hits and Shift, the replay, the helicopter. Ours: `camera.rs`, measured only for the chase camera (`rebase/physics/README.md`).
Where to begin: `visuals/camera/` in the game's scripts (`camera_functions.lua`, `cameraselection.lua`, `intelligentcamera/`), then `find Camera_` and `live` of `dsf-code`, then `photos` of `dsf-pair` side by side.
