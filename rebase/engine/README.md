# The engine: Rust and Vulkan (resume here)

Driving around all of San Francisco as a normal program for Windows, built for Linux too. It reads the files of the user's game directly, nothing is exported.
Read only what the task needs:

| Task | File |
|---|---|
| light, edges, styles, moods, frame generation | `PICTURE.md`; the longer plan: `GRAPHICS.md` |
| driving, damage, the ram, traffic, props, sounds, weather on the car | `WORLD.md` |
| how the game does it: driving, camera, instruments | `../physics/README.md` |
| finding something in the game's program | `../code/README.md` |
| keys, mouse, pads, wheels, gears, photo mode | `CONTROLS.md` |
| Linux, macOS, ARM64, NVIDIA, Intel, other people's libraries, weak and strong computers, requirements | `SYSTEMS.md` |
| the game's files | `../FORMATS.md` |
| both side by side | `../compare/README.md` |

**Start:** `..\play.bat` (builds the first time). **Build:** `build.ps1`, about 8 s, also with the window open: the window starts the new version in the same place. So only leave working versions built. A trial while a window is open: the same `cargo build` with `--target-dir` in the temporary folder; `check_window.py` takes the path of a program.

**Menu:** Esc (`menu.rs`). Arrows, Enter and Esc, the mouse, or a pad. The game stands still meanwhile. There is no menu bar in the window any more.
**Order of the menu** (rebuilt 2026-12-28; the user: "it looks nice, but it is laid out a bit chaotically, that has to be thought through"; the look stayed; not judged):
- The main menu fits on the screen: what to do now (Resume, Shift, Repair the car, Back to start), what to drive and where (Cars, Places, Weather and traffic, Photo and film), the settings (Graphics, Sound and music, Controls, View and instruments), About, Exit. The first screen has the same pages in the same order (`doors`). In the free camera and in Shift the way back stands near the top.
- **Everything has one place.** Photo and film: photo mode, free camera, film editor, the last minute, recording to compare with the game. Controls: gears, keys, pad, steering wheel. Weather and traffic: also how many cars and people. Cars: also paint, body, indicators. The film editor has Format and sound, and New film, as pages of their own.
- **How rows look:** all values end in one column (`VEND`), whatever the leaning edge does; `>` opens a page; a switch is drawn as one; a value that can be changed has faint arrows on both sides, also when the row is not chosen (without them the user did not see that the resolution can be set); under the list stands what the chosen row is for (`Row::tip`); above the title the page Esc goes back to. Text only to be read (`info`: keys, About) cannot be chosen. The list scrolls only as far as needed (`scroll`).
- A new row: put it on the page it belongs to, not in the main menu; give it a tip when the name does not say it all (the user asked what "Wider map" was; it is now "Minimap: Near, Far").
**First screen and loading screen** (`Page::Start`, `Splash` in `menu.rs`, temporary, the user's wish of 2026-12-27): the program opens with ReDSF over the bay; `--resume` skips it. For a picture: `--menu start` or `--menu loading`.
**When something is wrong: the log** (`log.rs`, the user's wish of 2026-12-27): `target/release/logs/`, a file for every start of the window, a film, a drive or `--remote` (the last 20 of each). In it: settings, card, steps of loading, menu and keys, DLSS 5, slow pictures, mistakes, the speed once a minute.
  When no picture has come for 5 s (30 s while loading), a guard writes `HANG` and the functions the main thread stands in; `PANIC` and `CRASH` get such a list too. `DSF_LOGS`: another folder, `0`: none. A panic now ends the program with a message that names the file.
**Keys** (`controls.rs`, `CONTROLS.md`; listed in the menu under "Keys"): W S A D drive, Space handbrake, Left Ctrl boost, Left Alt ram, Left Shift or a click: Shift, B camera, mouse and arrows look round, Tab map, Q E M music, F11 full screen and back. The rest are the game's own, with the user's changes to them. **Pads** (`pad.rs`, SDL3): the game's buttons. **Wheels** (`wheel.rs`): set up in the menu. **Hall keyboards** (`depth.rs`): how deep a key is counts. Gears by hand (menu): R up, F down. Everything else only in the menu.
**Free camera** (from the menu): W A S D, C and Ctrl up and down, mouse or arrows to look, wheel for speed, Shift faster, Space lets the time of the car run, B back to the car.
**Styles** (`LOOKS`): Original, Console, Modern. Each keeps its own settings in `graphics.txt` next to the program. The menu calls them "Mode". On the command line: `--style "look=original quality=low"`.
**Graphics in the menu** (rebuilt 2026-12-28 at the user's word: only a few rows, everything else behind Custom; not judged):
- **Mode**, **Quality** (`Style::with_quality`): Potato, Low, Medium, High, Ultra, Max, Custom. From the most pictures in a second to the best picture, where speed does not count (Max draws at 150 %). Today's Potato is what was "Lowest" until 2026-12-28; the old Potato is gone.
- **Anti-aliasing**: Auto (`Style::settled`: FSR 4 when its library is there, else TAA; TAA in Modern Potato; in Original and Console the game's FXAA up to High, TAA above), Off, FXAA, TAA, FSR 4, DLSS (the last two only where they can work, `Style::ways`). **Frame generation**: on or off. Both, the weather and what belongs to the screen are not part of a level (`Style::like`).
- **Advanced**: only with Custom. Every setting; "Start from" takes over a level. Custom comes back as it was left (`[own NAME]` in `graphics.txt`), and any other change of a level's settings makes it Custom (`Looks::change`). In the film editor it is always open. "Best settings" are here too.
- **Resolution and window** (the row in Graphics shows both, "1920 x 1080, windowed"): the display mode, Fullscreen (the screen in another resolution, `ChangeDisplaySettingsEx`, given back when another program comes to the front; the driver may give the whole screen to the window, `VK_EXT_full_screen_exclusive`), Borderless fullscreen (always the size of the desktop), Windowed; the resolution, Enter shows all of them as a list (`Page::Sizes`); V-Sync; HDR. Window and size count only after "Apply". Kept in `window.txt` next to the program, F11 too. `Window::stand` in `win.rs`.
  **Not tried on the real screen:** the tests run beside it (`DSF_ASIDE`), where nothing is switched. Tested: the screen accepts every mode in the list (only asked), Vulkan takes the request without an error.
- Hour, weather, fog and mood are not here but in "Weather and traffic".
- A `graphics.txt` from before 2026-12-28 is understood: settings equal to a level are that level, others are Custom.

Time of the graphics card at 2560x1440, RX 9070 (2026-12-28, today's levels; an empty street, driving, `--frames 60 --gas 1`, FSR 4 from Low on in Modern, without DLSS 5):

| ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Modern | 3.0 | 4.5 | 5.0 | 5.9 | 9.0 | 17.9 |
| Original | 0.8 | 1.9 | 2.6 | 3.6 | 5.5 | 7.7 |

Before that, with the old levels (2026-12-27; Potato was 50 % without the simpler light, Max of Modern 125 %). Original: driving. Modern: standing at place 1 by day, Max without DLSS 5 and frame generation; in rain at night High 5.2, Ultra 7.6, Max 11.8:

| ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Modern | 3.3 | 3.2 | 3.9 | 4.9 | 7.9 | 11.5 |
| Original | 1.3 | not measured | about 3 | 4.4 | 5.3 | 9.9 |

Saved on 2026-12-27: `detail` (0 to 3 in the shaders) sets the number of rays. Original stops after two of the four shadow rays when they agree (light 3.5 → 2.5 ms, picture the same to the pixel). Path tracing goes two bounces instead of three, except in Max.
Faster Modern (2026-12-27, the same street before → after): Medium 4.5 → 4.1, High 6.7 → 4.9, Ultra 8.7 → 8.1, Max 17.7 → 11.5 ms. Part of it comes from drawing smaller: High 0.77 instead of 1, Max 1.25 instead of 1.5. The rest: light paths end by chance when they carry little (`bounce.comp`), one ray for the shafts, no sun rays in rain, mirror rays only where the road is wet.
Max of Modern also turns on DLSS 5 (only when the folder `nr` is there); the other levels turn it off (the user's wish, 2026-12-27). Frame generation is a setting of its own since 2026-12-28.

The times of Modern above are with TAA. FSR 4, the default since later that day, adds about 1 ms.

**What is not drawn** (`cull.rs`, 2026-12-28, the user's list of optimisations). The table above is from before it. On the weakest card the shapes took 17 of 23.6 ms, nearly all of it for points, not pixels. Now:
- The city's triangles are cut into chunks of up to 256. The card itself leaves out chunks off the screen or behind houses and writes the draw commands (one indirect call for a piece of the city). Two rounds, so nothing appears a frame late: what was seen in the last frame, then the rest against the depth of that (`hiz.comp`, `cull.comp`).
- Cars and people: equal points are joined, two coarser shapes (3 and 8 cm) where that is less than a pixel, and hidden ones are left out, glass too. `weave` in `carmodel.rs`.
- Original and Console: the list for rays holds only what is within 700 m, cars within 150 m.
- A collision no longer stops the picture: dents on several threads, all ray structures of a car built in one command (10 ms of the card before). The slowest frame at the crash fell from 17 to 9 ms in Modern High.
- `DSF_NO_CULL=1`: without the culling on the card, to compare. The picture is the same (`shots.py`: 17 of 17 to the pixel; the coarser cars differ in at most 0.015 % of the pixels).

| ms of the card, 60 cars and 60 people | Before | Now |
|---|---|---|
| card inside a Ryzen 9800X3D, 720p, Original Potato, (839, 2152) | 23.6 | 12.2 |
| the same card, Modern Potato | 62.5 | 51.9 |

**Weak computers** (2026-12-28, not judged by the user). The level Lowest, **called Potato since later that day**, `simple` in `Style`, `THRIFT` in the shaders. Card inside the Ryzen, 720p, 60 cars and 60 people:

| ms | Potato | Lowest |
|---|---|---|
| Original | 11.9 | 9.6 |
| Modern | 50.0 | 37.2 |
| Modern, night and rain | 65.2 | 51.3 |

- Modern Lowest: rays for the shadow and the light around only for every second pixel of a frame, like a chessboard (`SKIPPED`; `calm.comp` fills in the rest), one round of smoothing less, no second ray to the sun in reflections, mirrors up to 300 m, cars far away only as their picture, no relief and material maps, our own smoothing instead of FSR 4, fewer steps in the motion blur. Original Lowest: the shadow baked by the game, no rays.
- **Seen:** small dark dots around the moving car; at night in the rain grainy reflections of windows on the road just beside the car (`wet` in `light.comp` spreads them less here, which helped only partly). They come from our smoothing of edges (`still.comp`), Potato with `edges=2` has them too.
- **Memory:** ray structures are pressed after they are built (`Accel::press`, `City::tidy`): all of it 1530 → 1267 MB at 720p. Every level has it.
- **Dents** are worked out by another thread and come a few pictures late, only in the window (`carmodel::LATER`; films and tests wait). Ends in the same picture. The time of a real crash in the window was not measured.
- **Slow processor:** held to one core of the 9800X3D a frame takes 1.03 instead of 0.93 ms, the longest 10.0 instead of 4.8. Nothing to do there; a really slow processor was not tried.
- **The jerk of 432 ms** at a first start did not come back in two first starts of new shaders (longest frame 46 ms). Loading takes 16 s then instead of 1.3: the driver translates the shaders.
- **Mistake found:** our smoothing can give a colour a little below zero; the logarithm in `post.comp` made the exposure NaN for good and the picture 1.7 times too bright (Potato with `edges=2`). Older than this work, fixed.
| RX 9070, 1440p, Original Low, the same place; (-320, 1948) | 2.19; 1.96 | 2.17; 1.78 |
| RX 9070, 1440p, Modern High, the same place; (-320, 1948) | 6.17; 7.29 | 6.41; 7.25 |

On the RX 9070 the shapes fell by 0.1 to 0.25 ms, but the whole frame hardly changed: there the time goes to rays and smoothing. Since this change the sum also counts "new things" (cells and dents sent to the card), which was left out before.
*Skipped, because it is there*: frustum culling, back faces, plain shapes of the far city, baked light, atlases of the game, leaves as flat pictures, places for cars used again (`slots`), shared blocks of memory, half-size numbers in the city's points, rain and thunder made of noise, procedural clouds, waves and litter.
*Tried and left out*: link time optimisation (the program 1 % smaller, 62 s to build instead of 16; the processor needs about 1 ms a frame and is not what holds it back). *Not done*: smaller points for cars (fetching them is not what costs).

**Small pictures of the cars** (`icons.rs`): the game has none, so `ReDSF.exe --icons` takes them (150 cars, 22 s) into `car-icons-150.png` next to the program. The menu starts it by itself the first time. Badges of the makes come from the game's `vehicles_font`.

**Everything in one exe:** `DriverSF.exe` (3.37 GB, not in the repository): the program, 9 files of the game and 474 textures. Make it again with `build.ps1`, then `target\release\ReDSF.exe --pack DriverSF.exe`. Windows cannot start an exe over 4 GiB, so DLSS 5 (`nr/`, 1.2 GB) stays outside.
It has the game's data inside, so it is only for the user. Give others only the small `target\release\ReDSF.exe`: it asks for the folder of their game. Not checked on another computer.

## State (2026-12-27)

| What | Result |
|---|---|
| city | 532 cells, full detail up to 900 m read while driving, simple blocks from the game beyond |
| cars | 150 of 150 drive |
| data | meshes, materials, collisions, parameters and skies: 0 differences from the Python parsers (`check_data.py`) |
| physics | 12 thousand beats from three recorded drives: engine, gearbox, springs and brakes to a fraction of a per mille, tyres, acceleration and rotation to about 2 %, pitch and roll 3-15 % (90 % of beats) |
| ground | 47.8 thousand places touched by wheels in the game: none missing, median height error below 0.5 mm, the same surface in over 99.5 % |
| Original | median error 0.010 against the running clean game, 24 places and 19 moods |
| Modern | rewritten 2026-12-26 and 27 (`PICTURE.md`) |
| tests | `test.py --changed`, 2026-12-28: 19 passed, 3 only measured, 0 failed; `shots.py`: Original unchanged to the pixel. Two known worse numbers: kerbs 0.8 → 0.9 and 0.8 → 1.2 mm; times stuck 39 → 0 |
| Vulkan | validation layer: 0 errors in Original, rain and a night storm, with every method of frame generation and FSR 4 |

Speed at 2560x1440 on an RX 9070: about 150 fps standing still, measured before the rewrite of Modern. On 2026-12-27 the old and the new Modern took the same time side by side (card 11.3-12.2 and 12.0 ms), but another program was using the card, so the real number was not measured again.

**Not checked:** the user's verdict on the new Modern as a whole; Anti-Lag 2 and FreeSync (they switch on, the effect was not measured); a real NVIDIA or Intel card (DLSS was never seen working); Linux on a real card; macOS and ARM64 at all; a longer drive.

## The program alone

`python ../release.py` makes `target/ReDSF-<version>-windows.zip`: the exe, a note and the licences. The version is in `Cargo.toml`. Nothing of the game is inside; the script stops when it finds a trace of this computer.

- **Folder of the game** (`data.rs`): `DSF_GAME_DIR`, the remembered one (`game-folder.txt` next to the program), folders above the program, then Steam and Ubisoft Connect with a question, then a window to choose it, again until it is right. Later: menu, About. Test: `check_first_start.py`.
- **Discord** (`discord.rs`): the car, the style and the weather. **`APP` is empty, so it is off**: the user has to make an application on discord.com/developers, give its number and upload `docs/icon.png` there as "icon". Tried only with a stand-in for Discord (`check_window.py`).
- **Icon and version**: `build.ps1` (rc.exe) and `build.rs`, from `docs/icon.ico`; `docs/logo.py` draws it.

## Build and code

- Rust. Other people's libraries since 2026-12-28: winit (window, keys, mouse) and rfd (questions, choosing a folder), both built in; SDL3 (pads, wheels, sound outside Windows), NRD and DLSS as files beside the program or left out (`SYSTEMS.md`, "Libraries"). `vk.rs` is made by `vk.py` from the SDK headers: run it after using a new `Vk…` name.
- Windows: the linker and libraries come from Visual Studio and the Windows SDK (Rust finds them itself). Linux and macOS: `cargo build --release --locked`. Shaders are compiled everywhere by `build.rs` with `glslc` (Vulkan SDK, or the package `glslc`) into `target/spv`. What belongs to one system stands in `system.rs` and `system/`.
- The game's files: `pack.rs`, `map.rs`, `cars.rs`, `media.rs`, `data.rs`. Physics: `vehicle.rs`, `collision.rs`, `camera.rs`, `water.rs`, `damage.rs`.
- Picture: `gpu.rs` (Vulkan), `render.rs` (order of a frame, settings), `city.rs`, `cull.rs`, `carmodel.rs`, `smoke.rs`, `rain.rs`, `clouds.rs`, `sky.rs`, `hud.rs`, `menu.rs`, `icons.rs`, `relief.rs` (height of facades), `maps.rs` (roughness), `hd.rs`, `nr.rs`, `regen.rs`, `src/shaders/`. Films: `take.rs`, `film.rs`, `studio.rs`. `Frame` in `render.rs` must match `common.glsl`.
- A frame: a piece of the clouds → shapes → rays for shadows, bounced light and shafts → noise removal → light → glass, smoke, rain → edges and scale → DLSS 5 → camera effects → the game's picture → the frame in between → instruments.
- Without ray tracing (an older card or `DSF_NO_RAYS=1`) the original light works, with a plain spot as the car's shadow.

## Tests

- **"Not responding" after the start** (found through the log on 2026-12-27): a frame had room for 5 parts, but DLSS 5, FSR 4, a generated picture and the picture that waits for its turn need more (`quality=best`). The panic was hidden, because tidying up waited for the graphics card for ever. Now there are as many parts as needed (`Gpu::more`), and `check_window.py` also tries the best settings and a mistake made on purpose (`DSF_BREAK`).
  The first start of a new build loads for about 8 s instead of 1 s: the card's driver translates the shaders. **They are kept since 2026-12-27** (the user's wish; `Gpu::ready`, `keep`): `cache/shaders.bin` next to the program, about 1 MB, with a checksum; one of another card or a broken one is ignored. `DSF_CACHE`: another folder, `0`: none.
- `python ../test.py rust`: everything at once. The look: `python ../compare/shots.py`. Separately: `check.exe` (list in `src/bin/check.rs`), `python check_data.py 1` (the whole city and all cars), `cargo test --release --lib`.
- A picture without a window: `ReDSF.exe --shot file.png --place 2 --gas 1 --frames 120 --style "look=modern hour=night storm=1"`. Other options are at the end of `main.rs`: `--at x,z,heading`, `--look yaw,pitch` (radians, negative is up), `--every N` physics steps a frame, `--between file.png`.
- `python check_window.py`: tries the real window (menu, styles, quality, cars, free camera, mouse) beside the screen, with keys sent only to it; about 80 s, also a part of `test.py rust`. `--shot p.png --menu graphics` draws a page of the menu (names: `Page::named`; or the number of a make); `--menu main,cars,keys` draws several in one start, the further ones into `p-cars.png` and so on. The pages of the film editor need a drive in `DSF_FILMS`.
- `DSF_CHECK=1` with `VK_LAYER_PATH` on `Bin` of the SDK: Vulkan errors. `DSF_SHOW=1`-`6`: parts of the light (list in `light.comp`). `DSF_TIMES=1`: card times in the window's title. `DSF_BOLT=1`: a lightning that stays, seen towards heading 23°.

## Next

**Released on 2026-12-28 as 0.1.2-alpha.1, and the same engine with DLSS and the licence as 0.1.2-alpha.2**: everything below is committed and public. The window on winit, Linux, ARM64, macOS, NVIDIA and Intel: `SYSTEMS.md`, "State". **Next:** the user drives and judges what waits below; testers with a GeForce, an Intel card, a real Linux and ARM64; then point 3 of the to-do list. VR is put aside at the user's word (`SYSTEMS.md`, "VR": works with a pretended headset, the cabin is too dark).

**Waiting for the user's verdict** (written on 2026-12-27 and 28; details in `WORLD.md` and `PICTURE.md`):

| What | Try |
|---|---|
| **the new order of the menu** (new) | is everything where you look for it; the first screen, Cars, Controls, the film editor; mouse and pad |
| **the new graphics menu** (new) | Mode, Quality, Advanced with Custom; **Resolution on the real screen**: Fullscreen in another resolution, Alt+Tab out and back, Borderless, Windowed, F11 |
| **keys, mouse, pad** (new) | the camera with the mouse without a click: speed, how soon it goes back; in Shift the mouse flies; the pad: steering, triggers, right stick, how it shakes |
| **Tanner** (new) | he and the other drivers now sit in the cars in every style, also after Shift; before only in Modern |
| **Shift** (new) | Left Shift up, fly with W S A D and the mouse, up and down or the wheel for the height, Left Shift takes the car when let go, Z back to the own one; from 6 m up to 6 km |
| **Modern, the user's list** (new) | motion blur at speed, "Colour grade" in Graphics, Custom, Advanced (five of them; is "Warm film" right as the default?), headlights in the air at night and in rain, sparks at a wall, smoke of a drift, people close up; `PICTURE.md`, "2026-12-28, the user's list" |
| the square shadow from the film | gone? Drive in rain and storm and look at the road around the car |
| **speed** (new) | does anything vanish, blink or appear late: houses at corners, far cars and people, cars behind glass; is the jerk at a crash gone |
| walls and ramps | barriers of the motorway (they threw the car up), the entrance of the Golden Gate (an invisible wall, also in four other places), tunnel mouths, ramps and the ramp truck |
| other cars | dents, changing lanes and overtaking, lights at night, blows that no longer throw them through walls, the big crossing by the freeway |
| our car | the wheel after a hard front hit, indicators and their ticking, boost, the ram (Left Alt), state of the car |
| the city | traffic lights, things that fall over and their sounds, water from a hydrant, music, traffic, people |
| weather | snow and water that fall off while driving, snow that covers a standing car, blizzard, fog in the settings. Snow only changes the look and stays so (the user) |
| picture | Modern as a whole ("like a game from 2027"), real materials, FSR 4 and frame generation, "Best settings"; Original and Console with night, rain and snow; no yellow block in the sea beside a car on its side |
| the program | the menu with the mouse, levels of quality, the free camera, the photo mode, films (`../film/README.md`). With which style should a new person start: now Modern |

**To do: the user's wishes of 2026-12-28**, in this order:

1. Controls: `CONTROLS.md`, from point 7 of its plan on. VR (`SYSTEMS.md`, "VR") when the user asks for it again.
2. Systems: `SYSTEMS.md`. Written for Linux, macOS, ARM64, NVIDIA and Intel; left: real devices, FSR 4 through Vulkan, old devices, Android through GameNative and Winlator, the mod.

3. **What LARecomp has and we have not** (the user, 2026-12-28: "I want such features as they have, add to the to-do what we do not have yet"). LARecomp is a recompilation of Midnight Club: Los Angeles; this is its own announcement, pasted by the user, nothing of it was tried or read as code. The order inside each row is a proposal.

| | Already here | To do |
|---|---|---|
| Picture | Vulkan, rays for shadows, bounced light and reflections, HDR, FSR 4, FSR frame generation, sun shafts, Anti-Lag 2, DLSS and NRD (not checked on a GeForce), 50 to 200 % drawn size | XeSS, FSR 3.1 without Direct3D 12 for Linux, NVIDIA Reflex, DLSS frame generation; very wide screens (21:9, 32:9) and where the instruments stand on them; sizes down to 128x72 for fun; own textures from a folder, and writing the game's out to be changed (`hd.rs` already reads larger ones) |
| Speed | physics apart from the picture (the same at any fps), loading in 1.3 s | |
| Online | nothing | all of it, and only after missions and traffic: driving together, a server anybody can run, a list of servers, chat, friends, traffic that is the same for all, number plates with names, leaderboards, tournaments, checks for fair play |
| Cars | 150 cars, paint, body, damage | own garage with names and order, number plate, height, camber and place of the wheels, tyres, colour of the lights, stickers and carbon, saving and sharing a look as a file |
| Cameras | chase, bonnet, bumper, free, photo mode, film editor | a mirror, the driver's eyes with hands on the wheel, distance, height and angle of every camera in the menu ("All cameras of the game 1:1" below comes first) |
| Controls | the game's keys and the user's changes to them, mouse look, pads with rumble, triggers of DualSense and Xbox, wheels with force, gears by hand | changing keys and pad buttons in our own menu (now only in the original's); speed of the mouse; the whole menu tried on a television |
| Comfort | pause menu, km/h and mph, the game's music, a log, Discord (off: no application number yet) | several saves and copies of them (there is nothing to save before missions), colour of the interface as HEX, own music from a folder (MP3, FLAC, OGG), loading mods from a folder with order and switches, difficulty |
| Installing | finds the game by itself, one zip | a program that updates itself, with a copy of the settings and the way back to the version before; a list of mods to choose from; the same on Linux |

   First, because small and seen by everybody: keys in the menu, the driver's eyes and mirror, very wide screens, own music, own textures from a folder. Then the garage. Online last.

4. **Cars from Forza, ported into the engine** (the user, 2026-12-28: "we do it"). Begin with driversf-forza (MIT): its converter `forza2dsf` puts Forza's cars into the original game; whole copy: `git show 11a3d25:rebase/lib/driversf-forza/<file>`. Everybody uses the files of their own copy of Forza: no model, texture or sound of it goes into the repository or a release. The source is Forza Horizon 2 for Xbox One (the user, 2026-12-28). `forza2dsf` and its parser know only the Xbox 360 files, so they help with the parts of a car and the materials, not with reading; the format comes from what the FH2 modding community knows. Proposal: the engine takes the cars directly, not through Driver's format, so that shape and materials stay whole. First step: one standing car (shape, paint, glass) beside the same car of Driver.
   **How it is built (the user agreed on 2026-12-28; the work itself is for later):** no program of its own. In the menu, Cars, "Add cars from Forza": choose the folder with the unpacked files (remembered like the game's), tick cars or take all, a bar shows the progress while one can drive on, finished cars appear in the list. The work is done by a second copy of ReDSF in the background, as with the small pictures of the cars, so a mistake there does not stop the game.
   Each car is one file in `cars/` beside the program, in a format of ours with the version of the importer (old ones are offered to be made again); deleting the file removes the car. Other sources, for example Blender, can write the same format later.
   Order: the command alone first (`ReDSF --import-car`) with one car, then lamps, wheels, the cabin and driving, the menu only when the cars look right, damage last. The program does not unpack Forza's files, and the text for players has to say so.
5. **Textures made in Blender, for Modern** (the user, 2026-12-28: "later"). An idea, not worked out: make or bake better surfaces (colour, roughness, relief) in Blender and use them only in Modern. Original and Console stay as they are. The user once saw no change from 4x textures, so try it first on what the chase camera sees: road, facades.

**After that** (the order of 2026-12-27, without what is written):

1. Driving against the game: `../compare/README.md`, "Next: driving". Moving on along a wall with the throttle on: the game's code is found, `contact.change` 0x894600 (`../code/README.md`, "Next", 1).
2. The wheel after damage, and hanging bonnets, boots, doors and bumpers with the game's own springs and stops (ours are made up): `WORLD.md`, "Damage".
3. Smoke of the tyres ends in a straight hard line on the road: repaired in Modern (2026-12-28), still so in Original and Console.
4. Traffic and sounds: the game's own animations of people (AGRA in `character_global.fchunk`), sitting and standing people, hands of the driver along the rim; sirens, horn, reverb, tunnels, voices, the game's model of wind; ambience by the game's own zones instead of the guessed ones (`beat` in `sound.rs`).
5. The roadmap: hints, colour of the speedometer, the map that unfolds (it and its interface differ from the game's), all animations, garages, the whole interface, missions and their engine, cutscenes, a framework for mods, what Shift still misses (`WORLD.md`, "Shift"), "znaczki" (ask what the user means: tokens or signs on the map), the whole story.
6. The picture: `PICTURE.md`, "Still missing", then `GRAPHICS.md`. Original and Console stay as they are.
7. **All cameras of the game 1:1** (the user, 2026-12-28: "for later"): every view of the car (chase, further chase, bonnet, bumper, the driver's eyes), looking left, right and back, the camera of the ram, jumps, hard hits and Shift, the replay, the helicopter. Ours: `camera.rs`, measured only for the chase camera (`../physics/README.md`).
   Where to begin: `visuals/camera/` in the game's scripts (`camera_functions.lua`, `cameraselection.lua`, `intelligentcamera/`), then `find Camera_` and `live` of `dsf-code`, then `photos` of `dsf-pair` side by side.
8. Tools for the game's code: `../code/README.md`, "Next" (the first try with the running game, then a trial of naming functions with Haiku agents).

Before any download: say what, from where, how big and under which licence, and wait for the user's yes. Long work on the graphics card only in small batches and after asking (it crashed the driver once).
