# The engine: Rust and Vulkan (resume here)

Driving around all of San Francisco as a normal program for Windows, built for Linux too. It reads the files of the user's game directly, nothing is exported.
Read only what the task needs:

| Task | File |
|---|---|
| light, edges, styles, moods, frame generation | `PICTURE.md`; the longer plan: `GRAPHICS.md` |
| driving, damage, the ram, traffic, props, sounds, weather on the car | `WORLD.md` |
| how the game does it: driving, camera, instruments | `physics.md` |
| finding something in the game's program | `code.md` |
| keys, mouse, pads, wheels, gears, photo mode | `CONTROLS.md` |
| Linux, macOS, ARM64, NVIDIA, Intel, other people's libraries, weak and strong computers, requirements | `SYSTEMS.md` |
| the game's files | `FORMATS.md` |
| both side by side | `compare.md` |

**Start:** `..\play.bat` (builds the first time). **Build:** `build.ps1`, about 8 s, also with the window open: the window starts the new version in the same place. So only leave working versions built. A trial while a window is open: the same `cargo build` with `--target-dir` in the temporary folder; `check_window.py` takes the path of a program.

**Menu:** Esc (`menu.rs`). Arrows, Enter and Esc, the mouse, or a pad. The game stands still meanwhile. There is no menu bar in the window any more.
**Order of the menu** (rebuilt 2026-12-28; the user: "it looks nice, but it is laid out a bit chaotically, that has to be thought through"; the look stayed; not judged):
- The main menu fits on the screen: what to do now (Resume, Shift, Repair the car, Back to start), what to drive and where (Cars, Garages, Places, Weather and traffic, Photo and film), Settings, Mods, About, Exit. **Settings** has one row for a kind: Graphics, Resolution and window, Sound and music, Controls, View and instruments, Language, Menu. What is bought with money, the boost too, is under Garages; updates and help when something does not work are under About, its long text under Information. The first page of the game has no room for the pages of the city, so with "Menu: Original" they stand in Settings, under "Car and city". The first screen has the same pages in the same order (`doors`). The small pictures of the cars (`icons.rs`) show each car in the paint of its card in the game's garage, and a car taken from the menu begins with that paint (`cars::first_paint`, 2026-12-28); "Paint" changes it afterwards. The makers' badges are the game's (57 to 98 pixels wide, it has no larger ones); a sheet of one's own takes their place: `badges.png` among the program's own files (`Menu::badges`), the game's sheet of 1024 x 500 made larger, with its transparent ground and everything at its old place. It is made from the game's files, so never in the repository. The window begins 40 m down the street from the first place of the list, in the sun (`START` in `main.rs`, 2026-12-28), and "Back to start" leads there; pictures and comparisons with the game keep the old place. In the free camera and in Shift the way back stands near the top.
- **Everything has one place.** Photo and film: photo mode, free camera, film editor, the last minute, recording to compare with the game. Controls: gears, keys, pad, steering wheel. Weather and traffic: also how many cars and people. Cars: also paint, body, indicators. The film editor has Format and sound, and New film, as pages of their own.
- **How rows look:** all values end in one column (`VEND`), whatever the leaning edge does; `>` opens a page; a switch is drawn as one; a value that can be changed has faint arrows on both sides, also when the row is not chosen (without them the user did not see that the resolution can be set); under the list stands what the chosen row is for (`Row::tip`); above the title the page Esc goes back to. Text only to be read (`info`: keys, About) cannot be chosen. The list scrolls only as far as needed (`scroll`).
- **Beyond the original** (2026-12-30) is a page behind Mods, not a row of the main menu: the switches of `beyond.rs` (`WORLD.md`). A tip longer than about 65 letters is drawn smaller and cannot be read.
- A new row: put it on the page it belongs to, not in the main menu; give it a tip when the name does not say it all (the user asked what "Wider map" was; it is now "Minimap: Near, Far").
**First screen and loading screen** (`Page::Start`, `Splash` in `menu.rs`, temporary, the user's wish of 2026-12-27): the program opens with ReDSF over the bay; `--resume` skips it. **Switches for a start** (`flags.rs`, the user, 2027-01-01; they change no setting): `--skip-intros`, `--go` (no menu either), `--car`, `--at`, `--dare`, `--window`, `--fullscreen`, `--mute`; `--help` prints them. For a picture: `--menu start` or `--menu loading`. The name ReDSF there and at the top of the menu is drawn from shapes (`logo.rs`) for the height it has on the screen: the letters of the game's font (Agency FB) are pictures 31 pixels high and were blurred at that size. The shapes were drawn by hand after these letters.
**When something is wrong: the log** (`log.rs`, the user's wish of 2026-12-27): `target/release/logs/`, a file for every start of the window, a film, a drive or `--remote` (the last 20 of each). In it: settings, card, steps of loading, menu and keys, DLSS 5, slow pictures, mistakes, the speed once a minute. **Was anything changed?** (`origin.rs`, the user's wish of 2026-12-29): "code of ReDSF: the ORIGINAL code" only when the program was built from a commit that is in Refilewski/ReDSF, with no file changed; otherwise MODIFIED with the names of the files, or UNKNOWN without git (`build.rs`). Beside it the SHA-256 of the program, to compare with the one in the release; mods on and off; 13 of the game's files against a clean 1.04 (size and 256 samples, a small change may slip through); Vulkan layers. A hint, no proof: who changes the code can change this too. When the card reads a wrong address, the log names the buffer there and the line that made it.
  When no picture has come for 5 s (30 s while loading), a guard writes `HANG` and the functions the main thread stands in; `PANIC` and `CRASH` get such a list too. `DSF_LOGS`: another folder, `0`: none. A panic now ends the program with a message that names the file.
**Safe options and the detailed log** (`safe.rs`, the user's wish of 2026-12-29; tried on Windows by `check_safe.py`: crash, question, No, Yes, off under About): when the last start of the window ended with a crash, a mistake of the card or a hang, the next one asks "The game was unstable the last time. Do you want to turn on safe options?". Yes: no ray tracing, no DLSS, FSR, NRD or AMD extensions, no screen of its own, the picture of Original at Medium. The user's `config/graphics.txt` is not touched, the picture is kept in `graphics-safe.txt` meanwhile. They stay on (`safe-options.txt`) until they are switched off under About. `DSF_SAFE=1`: on, `0`: off and no question; `DSF_ASIDE` never asks.
  The detailed log is on with safe options, in the start after a crash, with the switch under About or `DSF_DETAIL=1`: what the card offers and what was switched on, the times of the first five pictures, and a mark after every compute shader, so the line "the graphics card stopped" names the shader. A program that is ended without a word (by the system or a driver) leaves no sign in the log, so then nothing is asked.
**Language** (`lang.rs`, `words.txt`; 2026-12-28): the page "Language" offers the seven of the original's menu: English, French, German, Italian, Russian, Spanish and Polish. It counts at once and is kept in `config/language.txt`; without that file the language of the system is taken, else English.
The game's own texts (the card of a car in Shift) come from its `Locale/<language>/global.fchunk`, what is missing there from the English one. The names of the cars stay English, because the small pictures of the cars follow their order. The program's texts stand in the code in English, and `say` looks them up in `words.txt` only where they are drawn, so logs, reports and Discord stay English.
**A new text in the menu needs a line in `words.txt`**, otherwise it is shown in English. `DSF_WORDS=file` writes down every text that was shown and is not there. The translations were written with Claude and were not read by native speakers. Pictures for the tests are English; `--language polish` (also for the window) or `language polish` in `--remote` changes that.
There is no choice of the spoken language and no subtitles, as the original has: the engine plays neither missions nor voices yet.

**Keys** (`controls.rs`, `CONTROLS.md`; listed in the menu under "Keys"): W S A D drive, Space handbrake, Left Ctrl boost, Left Alt ram, Left Shift or a click: Shift, B camera (behind, bonnet, bumper, the driver's eyes), mouse and arrows look round, Tab map, Q E M music, F11 full screen and back. The rest are the game's own, with the user's changes to them. **Pads** (`pad.rs`, SDL3): the game's buttons. **Wheels** (`wheel.rs`): set up in the menu. **Hall keyboards** (`depth.rs`): how deep a key is counts. Gears by hand (menu): R up, F down. Everything else only in the menu.
**Free camera** (from the menu): W A S D, C and Ctrl up and down, mouse or arrows to look, wheel for speed, Shift faster, Space lets the time of the car run, B back to the car.
**Styles** (`LOOKS`): Original, Console, Modern. Each keeps its own settings in `config/graphics.txt` next to the program. The menu calls them "Mode". On the command line: `--style "look=original quality=low"`.
**Graphics in the menu** (rebuilt 2026-12-28 at the user's word: only a few rows, everything else behind Custom; not judged):
- **Mode**, **Quality** (`Style::with_quality`): Potato, Low, Medium, High, Ultra, Max, Custom. From the most pictures in a second to the best picture, where speed does not count (Max draws at 150 %). Today's Potato is what was "Lowest" until 2026-12-28; the old Potato is gone.
- **Anti-aliasing**: Auto (`Style::settled`: FSR 4 when its library is there, else TAA; TAA in Modern Potato; in Original and Console the game's FXAA up to High, TAA above), Off, FXAA, TAA, FSR 4, DLSS (the last two only where they can work, `Style::ways`). **Frame generation**: on or off. Both, the weather and what belongs to the screen are not part of a level (`Style::like`).
- **Advanced**: only with Custom. Every setting; "Start from" takes over a level. Custom comes back as it was left (`[own NAME]` in `config/graphics.txt`), and any other change of a level's settings makes it Custom (`Looks::change`). In the film editor it is always open. "Best settings" are here too.
- **Resolution and window** (the row in Graphics shows both, "1920 x 1080, windowed"): the display mode, Fullscreen (the screen in another resolution, `ChangeDisplaySettingsEx`, given back when another program comes to the front; the driver may give the whole screen to the window, `VK_EXT_full_screen_exclusive`), Borderless fullscreen (always the size of the desktop), Windowed; the resolution, Enter shows all of them as a list (`Page::Sizes`); V-Sync; HDR. Window and size count only after "Apply". Kept in `config/window.txt` next to the program, F11 too. `Window::stand` in `win.rs`.
  **Not tried on the real screen:** the tests run beside it (`DSF_ASIDE`), where nothing is switched. Tested: the screen accepts every mode in the list (only asked), Vulkan takes the request without an error.
- Hour, weather, fog and mood are not here but in "Weather and traffic".
- A `config/graphics.txt` from before 2026-12-28 is understood: settings equal to a level are that level, others are Custom.

Time of the graphics card at 2560x1440, RX 9070 (2026-12-28, late evening, `python ../rebase/compare/measure.py speed`; an empty street, driving, FSR 4 from Low on in Modern, without DLSS 5):

| ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Original | 0.6 | 1.2 | 1.6 | 2.1 | 3.4 | 6.8 |
| Modern | 2.0 | 3.8 | 5.0 | 6.4 | 10.3 | 20.7 |

Measured right after the game was closed everything was up to 40 % slower; two rounds a minute apart agree. Earlier the same day Max of Modern took 17.9 ms and Original 0.8 to 7.7. The build of the afternoon, side by side, is as fast as this one, except for FSR 4 (`smooth edges`, about 0.9 ms at High and 2.2 at Max), which was not beside it. The small card in the processor, 1280x720, Potato: Original 7.6, Modern 31.7 ms.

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

**Small pictures of the cars** (`icons.rs`): the game's own cards have a grey background, so the engine takes its own (`Game::pictures`): 150 cars, once, on the loading screen of the first start, into `car-colours-150.png` next to the program. Since 2026-12-30: before, they were begun only when Cars was opened, and stayed empty for 25 s. Measured on an RX 9070 on 2026-12-30 (since 2027-01-01 about 5 s, see "The first start made shorter"): 12 s of the first start; `ReDSF.exe --icons` as a whole 24.6 s before, 13.8 s now, pictures the same (at most 7 of 255 in a pixel, two runs of the old program: 2). What helped: cars are read on four threads, the driver's seat is left out, no pause between the cars, and the points of a car are sorted with a quicker table on four threads (`carmodel::weave`; this also makes every change of the car shorter). Fewer than 14 frames a picture save 2 s and are seen. The finished file is read on a thread of its own after the start. A try that was cut off leaves `car-colours-150.part`: then the start does not try again, and the menu lets another copy of the program make them, as it does for a broken file. An empty file: none are wanted (the tests). Badges of the makes come from the game's `vehicles_font`.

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
| tests | `test.py --changed`, 2026-12-28: 21 passed, 3 only measured, 0 failed; `shots.py`: Original unchanged to the pixel. Kerbs 0.9 and 1.2 mm (0.8 before the engine's torque leaned the car, 0x8BEE70: right as it is); turning error in a drift against the recordings 10.3 → 6°; times stuck 39 → 0 |
| Vulkan | validation layer: 0 errors in Original, rain and a night storm, with every method of frame generation and FSR 4 |

Speed at 2560x1440 on an RX 9070: about 150 fps standing still, measured before the rewrite of Modern. On 2026-12-27 the old and the new Modern took the same time side by side (card 11.3-12.2 and 12.0 ms), but another program was using the card, so the real number was not measured again.

**Not checked:** the user's verdict on the new Modern as a whole; Anti-Lag 2 and FreeSync (they switch on, the effect was not measured); a real NVIDIA or Intel card (DLSS was never seen working); Linux on a real card; macOS and ARM64 at all; a longer drive.

## The program alone

`python ../release.py` makes `target/ReDSF-<version>-windows.zip`: the exe, a note and the licences. The version is in `Cargo.toml`. Nothing of the game is inside; the script stops when it finds a trace of this computer.

- **Its own files** (`data::own`; the user's wish of 2027-01-01): settings in `config/`, progress, the last place and what scripts of mods keep in `save/`, both beside the program; pictures, `logs/`, `cache/` and `mods/` stay where they were. What older versions left beside the program moves in at the start; of two the younger one counts. "Back to the version before" lays copies beside the program for a version without the folders (not `mods-kept`).
- **Folder of the game** (`data.rs`): `DSF_GAME_DIR`, the remembered one (`config/game-folder.txt` next to the program), folders above the program, then Steam and Ubisoft Connect with a question, then a window to choose it, again until it is right. Later: menu, About. Test: `check_first_start.py`.
- **Discord** (`discord.rs`, `Game::doing`): what is being done (driving with which car, choosing one, Shift, free camera, photo, film, running from the police with a clock of its own), style, hour, weather, VR; over the picture the film tokens, garages and bought cars; two buttons, download and server, which only others see. The application is the user's "ReDSF" (its number since 2026-12-28; the public key is not needed). The picture comes from `docs/icon.png` on GitHub, so nothing has to be uploaded. On by default, the switch is under About. The real Discord took a status of this form on 2026-12-28; the engine itself was tried only with the stand-in (`check_window.py`).
- **Icon and version**: `build.ps1` (rc.exe) and `build.rs`, from `docs/icon.ico`; `docs/logo.py` draws it.

- **Crash reports and numbers** (`telemetry.rs`, the question: `Page::Tell`): only after a yes, to `#reports` on Discord: `telemetry.md`.
- **Scripts of mods** (`script.rs`: the rooms for Lua and WebAssembly and the list of names; `modding.rs`: what the names read and do in the game; 2026-12-29): `SDK.md`, "Scripts". A new thing for scripts: a line in `GET` or `SET`, an arm in `script_state` or `carry`, a line in `check_script.py`.
- **Protection against harmful mods** (`guard.rs`, 2026-12-29): `MODS.md`, "Protection". `safe.rs` asks after a crash whether to start without mods.
- **New versions** (`update.rs`, the page: `Page::Update`; the user's wish of 2026-12-29): at every start of the window it asks GitHub for the latest release. When there is a newer one, the first screen asks once: Yes, No (chosen first, asks again at the next start), Never show again (`config/updates.txt`; back on under About, "Look for new versions"). Yes downloads the package of this system, checks size and SHA-256 against what GitHub says, unpacks it with the system's `tar`, changes the files and starts the new program. The old files go to `previous-version`; About, "Back to the version before" brings them back. Settings, saves and mods are not in a package and stay. When a file cannot be moved, all go back.
  Only a word and a link to GitHub: no package for this system (macOS), built from the source (`Cargo.toml` above the program), the game inside, a folder that cannot be written. `ReDSF.exe --update [look | back]` does the same without the window. A release has to keep the names of `release.py`; pre-releases are not offered.
  Tried on Windows by `check_update.py` with a made-up GitHub, also in the window. With the real release 0.1.4 too (2026-12-29, Windows, `--update` of a trial build called 0.1.3-r1: the same file as in the package, settings kept, and back). GitHub's answer may be a minute old right after a release. **Not tried**: Linux, a Mac. **Not there**: a signature of our own; whoever takes over the GitHub account could send out an update. Tests: `DSF_UPDATE` (another address), `DSF_UPDATE_PAGE` (pictures of the page).

## Build and code

- Rust. Other people's libraries since 2026-12-28: winit (window, keys, mouse) and rfd (questions, choosing a folder), both built in; SDL3 (pads, wheels, sound outside Windows), NRD and DLSS as files beside the program or left out (`SYSTEMS.md`, "Libraries"). `vk.rs` is made by `vk.py` from the SDK headers: run it after using a new `Vk…` name.
- Windows: the linker and libraries come from Visual Studio and the Windows SDK (Rust finds them itself). Linux and macOS: `cargo build --release --locked`. Shaders are compiled everywhere by `build.rs` with `glslc` (Vulkan SDK, or the package `glslc`) into `target/spv`. What belongs to one system stands in `system.rs` and `system/`.
- The game's files: `pack.rs`, `map.rs`, `cars.rs`, `media.rs`, `data.rs`. Physics: `vehicle.rs`, `collision.rs`, `camera.rs`, `water.rs`, `damage.rs`.
- Picture: `gpu.rs` (Vulkan), `render.rs` (order of a frame, settings), `city.rs`, `cull.rs`, `carmodel.rs`, `smoke.rs`, `debris.rs` (bits that fly) with `effects.rs` (the game's effects), `shadow.rs`, `rain.rs`, `clouds.rs`, `sky.rs`, `hud.rs`, `menu.rs`, `icons.rs`, `relief.rs` (height of facades), `maps.rs` (roughness), `hd.rs`, `nr.rs`, `regen.rs`, `src/shaders/`. Films: `take.rs`, `film.rs`, `studio.rs`; scenes played after a script: `play.rs`. `Frame` in `render.rs` must match `common.glsl`.
- A frame: a piece of the clouds → shapes → rays for shadows, bounced light and shafts → noise removal → light → glass, smoke, rain → edges and scale → DLSS 5 → camera effects → the game's picture → the frame in between → instruments.
- Without ray tracing (an older card or `DSF_NO_RAYS=1`) the original light works, with a plain spot as the car's shadow.

## Tests
- **The game without a card** (2026-12-29): `python ../try.py [word]`. `blank.rs` stands in for Vulkan: it answers what the engine asks at the start and does nothing else, so the whole `Game` runs unchanged, about 3 s a script (nearly all of it loading), four at once. Nothing can be read back from the card, so pictures, exposure and culling are not tested by it, and sound is off.
  A script (`compare/plays/*.play`) is an ordinary one of `--play` with `2.4 want siren = 0` (`> < >= <= =`, after `=` how far off it may be) and `2.4 tell speed x z`. Names: `Game::now` in `play.rs`; another car: `271.siren`. A script without a wish, or with a line after its end, is a mistake. The engine starts only once in a program, so each script gets its own.
  Sirens: `compare/lamps.py` compares the formula of the lamps in `surface.glsl` with `lamps.json`, measured once in the real game (`lamps.py record`).
  Tried with a broken engine too: with the handing over of the siren in Shift taken out, `siren_shift.play` names both wrong values.

- **A crash when the graphics are changed** (reported by the user on 2026-12-28, in 0.1.2-alpha.1 and alpha.2 too): with generated pictures the real one waits for its turn (`late` in `gpu.rs`) and was remembered only by its number; new settings deleted it and `Gpu::second` still showed it, 0xc0000005 in `amdvlk64.dll`. Now a deleted picture is forgotten (`Drop for Image`). The old build fell after 3 rounds of changes, the new one stood 25; `check_window.py` does it every time.
- **A crash at the very end** (0xC0000374 after a film of `--play` was whole, 2026-12-28): AMD's `amdihk64.dll` writes 4 bytes past a block of 8 bytes of its own and frees it when the program ends (`ExitProcess`). Usually nobody notices. Found by starting the program under a debugger: Windows then checks the blocks of the heap, without changes in the registry. Before the repair the broken block was found in both runs, afterwards in neither of two. Now `system::leave` ends the program when everything is written, without the libraries' tidying up; use it instead of `std::process::exit` wherever the graphics card was used. `--play` writes a log, and a broken heap leaves a `CRASH` with the list of functions.
- **Shadows and reflections of whole buildings were missing at random after a jump to another place** (found on 2026-12-28 by the comparison with the game: a pavement in the sun that lies in the shade there). The ray structures of new squares are made smaller "a few frames later", but calls were counted, not frames, and a jump calls `City::stream` several times before the card has answered; a wrong size left a square without shapes for the rays. In 8 starts it went wrong 6 times, without the step in none of 12, after the repair (`tidy` counts frames, `beat`) in none of 16. It needed a card with ray tracing.
- **"Not responding" after the start** (found through the log on 2026-12-27): a frame had room for 5 parts, but DLSS 5, FSR 4, a generated picture and the picture that waits for its turn need more (`quality=best`). The panic was hidden, because tidying up waited for the graphics card for ever. Now there are as many parts as needed (`Gpu::more`), and `check_window.py` also tries the best settings and a mistake made on purpose (`DSF_BREAK`).
  The first start of a new build loads for about 8 s instead of 1 s: the card's driver translates the shaders. **They are kept since 2026-12-27** (the user's wish; `Gpu::ready`, `keep`): `cache/shaders.bin` next to the program, about 1 MB, with a checksum; one of another card or a broken one is ignored. `DSF_CACHE`: another folder, `0`: none.
  **The first start made shorter, 2027-01-01** (the user's wish; RX 9070, 1280x720, medians of three turns of old and new): with empty caches, the driver's too, 8.8 -> 4.5 s, a usual start 3.0 -> 2.1 s, the 150 pictures of the cars 13 -> about 5 s (the card in the Ryzen: 157 -> 67 s). What did it: the city, the interface and the car are loaded while `light.comp.trace` is translated (3 s by itself, nothing makes that shorter yet); the six longest drawing shaders are translated beside it (`render::warm`, `looks`); the threads that read a car also unpack and sort it (`Car::ahead`); the sheet of scratches, one for all cars, is on the card once (`carmodel::SHEETS`), before every car sent its own; 7 pictures a car instead of 15. In the city about 110 of 921,600 pixels of Modern differ by more than 8 of 255, all in the noise of a cloud; two runs of the old program differ by up to 3,100. Tried without use: reading the cars of the traffic earlier.
- `python ../test.py rust`: everything at once. The look: `python ../compare/shots.py`. Separately: `check.exe` (list in `src/bin/check.rs`), `python check_data.py 1` (the whole city and all cars), `cargo test --release --lib`.
- A picture without a window: `ReDSF.exe --shot file.png --place 2 --gas 1 --frames 120 --style "look=modern hour=night storm=1"`. Other options are at the end of `main.rs`: `--at x,z,heading`, `--look yaw,pitch` (radians, negative is up), `--every N` physics steps a frame, `--between file.png`.
- `python check_window.py`: tries the real window (menu, styles, quality, cars, free camera, mouse) beside the screen, with keys sent only to it; about 80 s, also a part of `test.py rust`. `--shot p.png --menu graphics` draws a page of the menu (names: `Page::named`; or the number of a make); `--menu main,cars,keys` draws several in one start, the further ones into `p-cars.png` and so on. The pages of the film editor need a drive in `DSF_FILMS`.
- `DSF_CHECK=1` with the Vulkan SDK installed (`C:\VulkanSDK`; otherwise `VK_LAYER_PATH` on its `Bin`): Vulkan errors. Three "adjusting settings" are no mistakes. Addresses checked on the card: `VK_LAYER_SETTINGS_PATH` on a file with `khronos_validation.gpuav_enable = true`, `gpuav_buffer_address_oob = true`, `gpuav_descriptor_checks = false` (that one crashes on the RX 9070, 2026-12-29); the first start builds all shaders anew, with rays that takes minutes. `DSF_SHOW=1`-`6`: parts of the light (list in `light.comp`). `DSF_TIMES=1`: card times in the window's title. `DSF_BOLT=1`: a lightning that stays, seen towards heading 23°.

## Next

The plan: `TODO.md`, with a file for each task in `tasks/`. Nothing to be done is written here any more.
