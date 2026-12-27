# The engine: Rust and Vulkan (resume here)

Driving around all of San Francisco as a normal Windows program. It reads the files of the user's game directly, nothing is exported.
How the game drives, its camera and instruments: `../physics/README.md`. File formats: `../FORMATS.md`. Comparison with the game: `../compare/README.md`.

**Start:** `..\play.bat` (builds the first time). **Build:** `build.ps1`, about 8 s, also with the window open: the window starts the new version in the same place. So only leave working versions built.

**Menu:** Esc or ~ (`menu.rs`). Everything is in it: style, quality, every effect, cars, places, the free camera, keys. Arrows, Enter and Esc, or the mouse. The game stands still meanwhile. There is no menu bar in the window any more.
**First screen and loading screen** (`Page::Start`, `Splash` in `menu.rs`, temporary, the user's wish of 2026-12-27): the program opens with ReDSF over the bay; `--resume` skips it. For a picture: `--menu start` or `--menu loading`.
**When something is wrong: the log** (`log.rs`, the user's wish of 2026-12-27): `target/release/logs/`, a file for every start of the window, a film, a drive or `--remote` (the last 20 of each). In it: settings, card, steps of loading, menu and keys, DLSS 5, slow pictures, mistakes, the speed once a minute.
  When no picture has come for 5 s (30 s while loading), a guard writes `HANG` and the functions the main thread stands in; `PANIC` and `CRASH` get such a list too. `DSF_LOGS`: another folder, `0`: none. A panic now ends the program with a message that names the file.
**Keys:** listed in the menu under "Keys" (`KEYS` in `main.rs`). W S A D, space, C camera, **V free camera**, P paint, B body, R repair, T start, N record, Tab map, H instruments, F11 full screen.
F2 next style, F3 DLSS 5, F4 frame generation, F5 4x textures, F6 clouds, F7 next mood, F8 next colours (Modern), F9 ray-traced or baked light, F12 the same place in the real game, K dry → rain → storm → snow, L next time of day (Original and Console: day or night).
**Free camera:** W A S D, E and Q up and down, mouse held or arrows to look, wheel for speed, Shift faster, F lets the time of the car run, H hides the line of help.
**Styles** (`LOOKS`): Original, Console, Modern. Each keeps its own settings in `graphics.txt` next to the program. **Quality** (`Style::with_quality`): Potato, Low, Medium, High, Ultra, Max. It sets only what costs time; blur, mood, colours and so on stay. Another mixture is shown as "Custom". On the command line: `--style "look=original quality=low"`.

Time of the graphics card at 2560x1440, RX 9070 (2026-12-27). Original: driving. Modern: standing at place 1 by day, Max without DLSS 5 and frame generation; in rain at night High 5.2, Ultra 7.6, Max 11.8:

| ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Modern | 3.3 | 3.2 | 3.9 | 4.9 | 7.9 | 11.5 |
| Original | 1.3 | not measured | about 3 | 4.4 | 5.3 | 9.9 |

Saved on 2026-12-27: `detail` (0 to 3 in the shaders) sets the number of rays. Original stops after two of the four shadow rays when they agree (light 3.5 → 2.5 ms, picture the same to the pixel). Path tracing goes two bounces instead of three, except in Max.
Faster Modern (2026-12-27, the same street before → after): Medium 4.5 → 4.1, High 6.7 → 4.9, Ultra 8.7 → 8.1, Max 17.7 → 11.5 ms. Part of it comes from drawing smaller: High 0.77 instead of 1, Max 1.25 instead of 1.5. The rest: light paths end by chance when they carry little (`bounce.comp`), one ray for the shafts, no sun rays in rain, mirror rays only where the road is wet.
Max of Modern also turns on DLSS 5 (only when the folder `nr` is there) and frame generation; the other levels turn them off (the user's wish, 2026-12-27).

The times of Modern above are with TAA. FSR 4, the default since later that day, adds about 1 ms.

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
| Modern | rewritten 2026-12-26 and 27 (below) |
| tests | `test.py`, all groups, 2026-12-27: 20 passed, 3 only measured, 0 failed. Four known worse numbers: times stuck 39 → 54, steps in a wall 0 → 1, kerbs 0.8 → 0.9 and 0.8 → 1.2 mm |
| Vulkan | validation layer: 0 errors in Original, rain and a night storm, with every method of frame generation and FSR 4 |

Speed at 2560x1440 on an RX 9070: about 150 fps standing still, measured before the rewrite of Modern. On 2026-12-27 the old and the new Modern took the same time side by side (card 11.3-12.2 and 12.0 ms), but another program was using the card, so the real number was not measured again.

**Not checked:** the user's verdict on the new Modern as a whole; Anti-Lag 2 and FreeSync (they switch on, the effect was not measured); a real NVIDIA or Intel card; a longer drive.

## The program alone

`python ../release.py` makes `target/ReDSF-<version>-windows.zip`: the exe, a note and the licences. The version is in `Cargo.toml`. Nothing of the game is inside; the script stops when it finds a trace of this computer.

- **Folder of the game** (`data.rs`): `DSF_GAME_DIR`, the remembered one (`game-folder.txt` next to the program), folders above the program, then Steam and Ubisoft Connect with a question, then a window to choose it, again until it is right. Later: menu, About. Test: `check_first_start.py`.
- **Discord** (`discord.rs`): the car, the style and the weather. **`APP` is empty, so it is off**: the user has to make an application on discord.com/developers, give its number and upload `docs/icon.png` there as "icon". Tried only with a stand-in for Discord (`check_window.py`).
- **Icon and version**: `build.ps1` (rc.exe) and `build.rs`, from `docs/icon.ico`; `docs/logo.py` draws it.

## Modern

The user's wish (2026-12-26): "a game that looks as it should in 2026", with rain, storms, night and a car that floats. Verdicts so far: "water too repetitive" (rewritten since), patches in the storm sky, a night in rain that was too dark and smears from frame generation (all three fixed 2026-12-27, not seen by the user yet).

**2026-12-27, after "washed out" and "bleached floor" from Discord:** measured beside the game at seven places, the middle of the picture was up to twice as bright as there and black was grey. Now: less light in the haze near the camera (`air()` in `light.comp`, `shaft.comp`), a steeper curve, deeper colours and a darker day (`modern()` in `post.comp`), rain clouds with shape, darker leaves against the sun, no dry square under a car in the rain (`shade.comp`), thin bars between panes and flat signs in the relief of walls (`relief.rs`). Original did not change by a pixel. Not judged by the user yet.

**Rules:** keep the warm, hazy mood. Roads and pavements are dry in dry weather; they may be wet only in rain and storm. Effects must be visible from the chase camera.

| Part | Where | Notes |
|---|---|---|
| time of day | `sky.rs` | day, afternoon, golden, sunset, night (moon at 34°). A mood of the game changes it as much as it differs from the clear day |
| night | `light.comp`, `common.glsl`, `glow.*` | stars, street lamps from the city's objects (`map.rs` `lamps()`) that throw shadows (below), headlights and tail lights (`own()`), lit windows (`room()`): only facade tiles that have real glass, 545 of 1024, chosen in `relief.rs` |
| windows | `room()` in `common.glsl` | rooms behind the glass, with walls, lamps, furniture and people; from afar an even colour |
| paint, road | `surface.glsl` | flakes and clear coat, chrome; used asphalt (`road()`: darker places, oil, cracks), dry |
| lamps in the air | `shaft.comp` | at night street lamps light up the haze and the rain |
| rain | `rain.rs`, `rain.*`, `wet()` in `light.comp` | drops, a film of water under the open sky, puddles where the ground is flat and low, streaks of lamps. In slow motion of a film the drops and flakes get shorter with the pace (`slow`) |
| storm | `Storm` in `render.rs`, `bolt()` | lightning with a direction and strength, wind, higher waves |
| rain and thunder | `sound.rs` | synthesised; thunder comes later when it is far |
| sea | `water.rs`, `waves.glsl`, `sea.*`, `waves()` in `light.comp` | 10 long waves (`LONG`), the same in the picture and in the physics, plus 6 sizes of small ones. Foam, wake, rings of rain. Written again on 2026-12-27 after the user's verdict "it repeats terribly, the waves cross, from afar it looks very bad": all waves go with one wind (`WIND`, spread up to 35°), their tops are sharp (`exp(sin)`), and what is smaller than a pixel turns into roughness, so from afar there are patches of wind |
| floating | `Vehicle::float`, test `floats` | the car floats, rights itself and can be driven slowly (24 km/h after 10 s of throttle) |
| spray | `smoke.rs` `spray()` | behind the wheels in the wet |

- **Noise removal** (`calm.comp`; measured 2026-12-27). `--truth N` after `--frames` stops the moment and takes the mean of N frames without smoothing: what a denoiser should get. With `DSF_SHOW=3 --plain` the pictures can be subtracted (road and walls; on the body of the car the reference itself smears and says nothing).
  The past of the light from around is kept in 32 bits: in 16 small additions got lost and the light came out too dark. Mean error of 255 at place 1: driving 2.05 → 1.73, standing 1.42 → 1.04, for about 0.04 ms.
- **Neural denoiser** (`regen.rs`, `regen.comp`, `neural=1`, in the menu under every effect only when the library is there; **off by default**): AMD's FSR Ray Regeneration 1.2.1 for the light from around, through a small Direct3D 12 device in the same program (`d3d.rs`). The signed `amd_fidelityfx_denoiser_dx12.dll` came with OptiScaler in `nr/`; nothing was downloaded, and without it our own denoiser works. Needs an RX 9000 and Windows 11.
  **It loses to ours**, mean error against the reference: day driving 2.44 (ours 1.73), golden hour at place 4 2.35 (1.42), night 0.29 (0.24), standing 2.5 (1.04); noise stays beside the moving car; light smoothing 0.50 → 1.50 ms. It keeps more edges, for example on the body of the car. The light has one ray for 2x2 pixels, and the network is meant for one a pixel, which would cost about four times the rays (a guess at the reason).
  White noise instead of blue, the true colours and the true change of depth did not help. Not tried: the network for shadows (0.57 ms on an RX 9070 XT by AMD's table; our shadow is already close to the reference) and for reflections (5.3 ms). The user has not judged it.
- **Shadows of the street lamps** (2026-12-27, not judged by the user yet): one ray a pixel to one lamp, chosen by its share of the light (`oneLamp` in `common.glsl`, `LAMP` in `shade.comp`). The mean over many frames is the share of the light that is not in the shade; `calm.comp` smooths it like the shadow of the sun, and `light.comp` multiplies `lamps()` by it (`lit_`). The first light ray and the lit haze (from High up) ask in the same way.
  Off in Potato (`Style::lamps`). Mirrors still show lamps without shadows. Card at 2560x1440, night street with 30 cars and 30 people, before → after: High 4.58 → 5.48, Ultra 8.23 → 9.94, Max 12.07 → 14.73 ms; mean brightness 56 → 54 of 255.
- **Written 2026-12-27, late, not judged by the user yet** (only Modern; Original and Console stay the same to the pixel):
  - *Roads and walls close to the camera* (`rise`, `uneven` in `city.frag`): relief from the game's own pictures.
  - **Real materials** (`maps.rs`, `maps.py`, `src/maps/`, `real()` in `city.frag`, `glint()` in `light.comp`; `maps=0` turns it off, "Real materials (roughness)" under every effect): roughness and small slopes of 7 sets of ambientCG (CC0 1.0): Asphalt031, Concrete048 (pavements), Concrete046, Bricks105, Plaster002, Planks010, CorrugatedSteel005. The colours stay the game's.
    - `WALLS` in `maps.rs` says what each of the 1024 facade tiles is made of, chosen by eye; the ground goes by the names of the game's materials. Grass, earth, sand, cobbles, windows and signs have no map.
    - Joints of bricks and planks and the ribs of metal are taken out of the maps, because the game has painted its own.
    - The sun shines on it as on microfacets (GGX) instead of the game's two fixed powers. Roughness of the ground is raised by 45 % of what is missing to 1: with the numbers of the map a road against a low sun looked wet.
    - **What it gives**: a dry, warm sheen of the road against the sun, seen well at golden hour. From the chase camera with the sun behind or in the shade it is hardly seen (mean change 0.001-0.003 of 1), on walls also up close.
    - Card at 2560x1440, place 1: High 4.38 → 4.45, Ultra 7.97 → 8.06 ms. Not measured while driving in the window. Rays do not see the maps.
  - *Headlights and tail lights of up to 11 other cars* (`beams` in `common.glsl`, `light.comp`): one beam for a pair, one shadow ray for the strongest light.
  - *Traffic lights* (`SIGNAL` in `city.frag`, `Roads::signs`): the lamp that is on follows the crossing; yellow for 2 s after green.
  - *Drivers* (`people::sit`): in cars within 40 m, on the game's own seat markers, both hands on the rim. The grip follows the user's screenshots of the game (2026-12-27): hands high, at about ten and two, wrists lower than the rim, fingers wrapped round it, thumbs across it. The place, tilt and thickness of the rim are measured on each car's mesh (`Car::rim`, list: `check seats`) and the wheel turns with the hands. In the player's car **John Tanner** (the user's wish), his own model from the game (`people::tanner`). Not drawn in the view from inside. Fingers and faces do not move. The body fits each car (2026-12-27, the user saw Tanner's legs under the car): `Car::seat` measures the floor, the wall ahead, the door and the roof on the mesh; the heels stand on the floor, the knees stay inside, under a low roof the driver leans back. `check legs` tries Tanner in every car and the others in the cars of the traffic. To see it: `--traffic 0 --people 0 --portrait hands` (`driver`, `side`, `grip`, `palm`, `legs`, or own numbers `x,y,z,tx,ty,tz,fov`: metres from the middle of the steering wheel, left, up, ahead), somebody else in the car: `--driver 4`.
  - *Tyre marks* (`Marks` in `litter.rs`): the last 3000 pieces, from the player's smoking tyres and from cars that slide after a hit; not in the wet. *Leaves and paper* (`Litter`): 220 pieces within 42 m, moved by wind and passing cars.
  - *Dust and drops* (`soil.glsl`): dust low on the body, more after driving off the road, rain washes it off; drops on paint and glass in rain.
  - *HDR* (`hdr.comp`, `modern()` in `post.comp`, menu "HDR, brightness of white"): scRGB, highlights up to 900 cd/m2, off by default. **Never seen on a screen**: HDR is off in the user's Windows, and then the driver does not offer the format and the menu says so. The path itself ran without Vulkan errors in a forced try.
  - Card at 2560x1440, place 1, 36 cars and 36 people: day High 4.77, Ultra 8.43, Max 12.40 ms; night 6.03, 10.88, 16.10 ms.
- **Snow** (the user's wish, 2026-12-27; `snow=1`, bit `SNOW`): white ground, roofs and tree tops where the open sky is above (`snowed()`, `open_()` in `light.comp`), two wheel tracks 1.56 m apart in every lane (`city.frag`), own tracks of the tyres (`Marks::wheels`), wind-blown snow on cars but not on the glass (`dusted()` in `soil.glsl`), flakes (`rain.vert`), thick clouds, white ground in bounces and mirrors (`trace.glsl`). It does not change the grip. Card at 2560x1440, place 1, by day: High 4.18, Ultra 6.85, Max 11.13 ms, Max at night 14.09.
- **Rain, storm or snow, only one at a time** (user's wish): `Style::flip`, `Style::read` and `weather()`; test `weather_and_power`. The storm wins when a file has both.
- **Clouds**: a map of the whole sky, 4096 × 1024, is drawn in 64 pieces, one a frame, and two finished maps fade into each other. The cost does not depend on the resolution. After a change of mood or place the whole map is made in one frame (about 30 ms by calculation).
  The patches in the storm came from here: a lightning changed the light while the pieces were being drawn. The pieces now always get the calm light (`steady` in `render.rs`), and the flash is added to the finished clouds in `heaven()`.
  A layer at 950-2300 m, wind, shadow on the city. How many and how dark: `set[2]` in `render.rs`; shape: `cloud` in `clouds.comp`. Ideas: A. Schneider 2015, M. Wrenninge 2013; the code is ours.
- **Night in rain** has its own brightness in `post.comp`, and low clouds give back the light of the city.
- The red light behind the car fades out under it; it used to end in a hard line across the road.

## Sound and music (2026-12-27, not heard by the user yet)

The game's own sounds, played by its own rules: `wwise.rs` reads the banks and plays them, `vorbis.rs` unpacks the longer ones, `sound.rs` tells them what the cars do. Formats and where each number comes from: `../FORMATS.md`, "Sounds".
- **Works in tests:** engine and exhaust of 150 cars (19 of them made of grains), rolling, skidding, knocks of the springs, wind, hits, scraping, pops after letting the gas go, the city around, the menu. `check sounds file.wav [car] [city]` drives through ten situations without a sound card and writes a recording.
- **Mine, not the game's:** the noise of the wind (the game has a model of air), how hard a hit or a scrape is, which of the four kinds of ambience plays where in the city.
- **Missing:** sirens, horns, reverb, tunnels, voices, sounds of missions.
- **Music:** 76 songs of free driving in the game's order, with the artist and the title from the recordings. Menu, "Music"; keys M (on, off), comma and full stop (before, next). A panel shows the song for 5 s. Loudness of both is in `sound.txt` next to the program. No cover pictures of the songs were found in the interface packages (`media/GUI_*.fchunk`, `billboards.sp`, `Fonts`, `NonCityGadgets`: 168 pictures looked at). The "DRV SF" sleeve in the panel is the game's, probably `SocialUpdate_icon`; the buttons are drawn by us.
- `DriverSF.exe` (everything in one) has only the sounds of cars; the music alone is 1.2 GB.

## Traffic and people (2026-12-27, not judged by the user yet)

`roads.rs` (the game's road graph), `traffic.rs` (cars), `pilot.rs` (the program's own driver for films, `../film/README.md`), `people.rs` (people), drawn by `CarPainter::others`. How many: menu, "Traffic" and "People" (up to 60 each, 36 to begin with); kept in `sound.txt`.
- **From the game:** roads, lanes, pavements, which roads meet; the 14 models of its set "Free Drive"; 73 people with faces, clothes, colours and skeletons.
- **Ours:** how the cars drive (the "intelligent driver" model, crossings are reserved, two green phases of 10 s), blows between cars, the walk. The game's own animations (AGRA in `character_global.fchunk`) are not read.
- Nobody can be run over, as in the game: people jump aside.
- **Cost** at 2560x1440, Max, 36 cars and 36 people: 11.15 → 11.58 ms a frame; loading 0.75 s longer.
- **How many cars in one picture:** every car has its own materials in the frame's list, 64 numbers each (`dress` in `carmodel.rs`), with its paint, its lights and the light map it stands in; `Piece.car` is 1 + its first material. People are material kind 4: two bones move a point (`car.vert`), the rays see stiff pieces.
- **Missing:** no dents on other cars, no lane changes, no police. At the big crossing of the freeway a car can wait up to 87 s.
- Tests: `check roads [map.png]`. Pictures: `--traffic 36 --people 36`, one person from near: `--portrait 0`, the player's driver: `--portrait driver` or `side`.

## Frame generation, FSR 4, DLSS 5, 4x textures

**Frame generation**: the picture halfway between two frames. Instruments are drawn separately on both. It costs one frame of delay. F4 switches it, the menu ("Smoothness") chooses the method (`frames=0` to `3`; asked for by the user on 2026-12-27, not judged yet):

| Method | How | Card, 2560x1440 | Pixels off by more than 30 of 255: straight, turn, fast, night |
|---|---|---|---|
| 0 Frame blend | `flow.comp`: both pictures laid over each other; everything that moves is double | 0.20 ms | 4.5, 2.2, 8.2, 3.3 % |
| 1 Optical flow | `flow.comp`, own: movement found in the pictures alone, 7 levels; also follows shadows, reflections and smoke; ragged edges on the car at 150 km/h | 3.0 ms | 1.1, 0.7, 3.6, 0.8 % |
| 2 Motion and depth | `scatter.comp`, `between.comp`, own | 1.02 ms | 0.9, 0.7, 3.4, 1.2 % |
| 3 **FSR** (default) | `fsr.rs`: AMD's network, FSR frame generation 4.0.2 | 2.00 ms | 0.9, 0.5, 3.0, 0.7 % |

The error is against the true frame of the same moment, 1600x900, TAA. FSR is the closest in all four. Without the library method 3 becomes method 2. More than one picture in between (the library can make up to 4) is not written: the window shows one.

**FSR 4** (`fsr.rs`, `fsr.comp`; "Edges" in the menu, `edges=3`): AMD's network 4.1.2 for smooth edges and drawing smaller, the default in Modern when the library is there, else TAA. Visibly sharper than TAA on the pavement, walls and columns: at 67 % it looks better than TAA at 100 %. 2560x1440, driving, Ultra:

| Drawn size | TAA, whole frame | FSR 4, whole frame | only the edges: TAA, FSR 4 |
|---|---|---|---|
| 100 % | 8.4 ms | 9.4 ms | 0.2, 1.2 ms |
| 67 % | 4.6 ms | 5.3 ms | 0.2, 1.0 ms |
| 50 % | 3.3 ms | 3.9 ms | 0.2, 1.0 ms |

- Both libraries are AMD's own signed ones from `nr/OptiScaler`; nothing was downloaded. They run in Direct3D 12 (`d3d.rs`, the same bridge as the neural denoiser). `DSF_FSR=1` writes which version runs. A Radeon before the RX 9000 gets FSR 3.1 from the same files (by AMD's documentation, not tried).
- Settings saved before 2026-12-27 keep TAA: choose FSR 4 in the menu once.

**Motion and depth**, the details:
- Every pixel first says where it was half a frame ago (`scatter.comp`), which holds up for thin bars. Car numbers of the last frame are kept (`id_old`). Smoke is mixed by how much it covers. The edge of the car's shadow moves with the car, but not in rain or at night, where it cut out ragged patches.
- Against true frames of the same moment (4 cases, 1600x900): pixels that differ by more than 30 of 255: 0.5, 2.9, 1.2 and 1.4 % (before 0.7, 3.5, 1.2 and 1.4). Thin dark lines remain beside the bars of the bridge railing at 100 km/h.
- To try it: `--style "twice=1" --between m.png --shot r.png`; the true frame of the same moment needs half of `--every` and `twice=0`.

**DLSS 5** (`nr.rs`, `send.comp`, `tone.comp`): on a Radeon it is **OpenNR**, because NVIDIA's does not start there. The engine gives picture, depth and movement to `dsf-dlss5-helper.exe` (MIT, from dsf-enhanced), which runs the network and FSR 4.
- Files are in `nr/` (1.2 GB, not in the repository; another place: `DSF_NR_DIR`). The OpenNR libraries are unsigned and nobody has checked them. When something is missing or fails, the picture stays as it is and the window's title says why; log: `nr/helper.log`.
- **Strength** in the menu, 0.25x to 10x (`dlss5power` in the settings, `POWERS` in `render.rs`): how much of the network's change is kept. Checked at 100 % and 150 % (mean change 2.5 and 3.9 of 255). Lower values use the same formula but could not be checked, because the network serves **only one program at a time** and the user's window had it. Above 1x the change bends towards black and white instead of being cut off (`tone.comp`). Looked at: 1x, 3x and 10x; at 10x the edges of the car become ragged.
- At 2560x1440 the network takes 7 ms, about 10 ms with the transfer.
- **Which model** (0.8.2-opennr, 2560x1440, place 1 by day; four views looked at: day, golden hour, night in rain, driving). The pictures are hard to tell apart; the difference is the mean of 255 from the full model by day, where no network at all is 5.7:

  | Model | Network | Difference | In `[DlssNr]` of `OptiScaler.ini` |
  |---|---|---|---|
  | **small, optimized: the best choice** | 5.9 ms | 2.9 | `MochizukiExperimental=true`, `MochizukiOptimizedLayers=3` |
  | small (on now) | 6.8 | 2.9 | the default |
  | int4 Ultra Performance, Performance, Balanced, Quality | 9.2, 9.4, 9.8, 10.2 | 1.3, not compared, 1.1, 1.0 | `MochizukiInt4=true`, `MochizukiOptimizedLayers` 3 to 0 |
  | full | 11.8 | 0 | `MochizukiOriginalModel=true` |
  | danielblnc | 14.1 | 2.6, odd stars in the tail lights | `NrBackend=daniel` |
  | lmxxf small, full | 8.0, 12.1 with the transfer (small, optimized: 7.4) | 3.0, 3.0 | `NrBackend=lmxxf`, `LmxxfFitLarge=true`; it works inside at 1080p and refuses a larger picture without that switch |

  0.8.2 is no faster than 0.7.1 with the same model. Optimized models make their weights at the first use (about 7 s; sometimes the helper ends and the second start works). With the user's own look settings small and small optimized differ by 0.8.
- Version 0.8.2 is **in `nr/` since 2026-12-27** (the user's word), with the optimized small model; the one before is in `nr-0.7.1/`. Sources, 588 MB, ask before downloading again: OptiScaler-0.8.2-opennr.zip (github.com/MatheusFerreiraS/OpenNR-OptiScaler, GPL-3.0) and, from huggingface.co/datasets/zmodelerlover/amd-nr, mochizuki-0.8.2-opennr.zip (MIT), and only for lmxxf native-game-tiled-assets.zip and lmxxf-weights-small-1.zip. The weights are made from NVIDIA's models: never into the repository or a release.
- A copy of `nr/` for tests must not lie in the folder `TEMP` points to: OpenNR then takes the helper for a part of itself and does nothing.

**Parallax of the walls** (`city.frag` `wall()`, `relief.rs`): a ray through the height map, 22 cm deep, with its own shadow. A switch of its own since 2026-12-27 (`relief=0`, "Depth of walls" under every effect).

**4x textures** (`hd.py`, `hd.rs`): 474 files in `hd/` (2.3 GB, not in the repository), Real-ESRGAN. Read while driving; 0.5-0.7 GB more memory of the card. The difference is visible up close and small from the chase camera.
`python hd.py` makes the missing ones. At full load it crashed the user's graphics driver, so it works in small batches with pauses.

## Original

The PC game's light, sky, textures and picture; no volumetric clouds, 4x textures, frame generation or DLSS 5. The reference is **the game without any mods** (the user about pictures with mods: "that is not the original art style"). The clean game in free driving uses the mood `ClearDay` and the picture "PC as sold". Each look keeps its own changes; "Put this look back as it came" undoes them.

Measured in the running game or read from its files and shaders, all of it in the code:
- **Shadows** come from things up to 150 m towards the sun, counted from a point 30.5 m in front of the camera, and up to 225-425 m in 13 fields of the city with tall buildings (`shadows.lua`). They fall only on the ground and pass into the baked ones between 42 and 60 m; houses, trees and posts have only baked light. Wires cast them as full strips, nets with an alpha threshold, stickers on walls do not. `g_shadowDepthOffset` is 1.53 m for the car, 0 for the city.
- **Paint and glass** reflect the scene of the last frame (`shown` in `surface.glsl`). The reflection is multiplied by (a*sun + b*ambient + 0.25)*`vehEnvmapmultiplier`; a and b are 0.75 divided by the brightness of the mood's sun and ambient. Lamps: `vehColourBoost`. Windows: `envmapmultiplier`.
- **The shadow under the car** is a picture from the game (`SfxMisc.fchunk`, `001225264199ae21`). The rule for the size of the four darker spots under the wheels is mine.
- **Sea** (`ripples` and the WATER branch in `surface.glsl`), 2026-12-27: the picture of the water is one photograph of the bottom of the whole bay, laid once over the world, not a tile. Over it drift two maps of waves, 10 and 167 m wide. Sizes, paces and the strength of the mirror are the constants the running game gives to its program `water/sea_01`. Difference 0.011-0.012; before, with our own guess, 0.060.
- **Lamps glow by day**; a standing car keeps its brake lights on. Indicators are missing.
- **Haze** is worked out at the vertices and cut to zero there, so large triangles under the camera have more of it (`deep_`). It grows linearly with distance.
- **Glow** adds up three smaller sizes (320x180 to 80x45), in each a vertical and a horizontal blur (`cross_`). Its tint is one number for all three colours.
- **The sky hides** everything beyond about 8.5 km. The game draws distant hills into narrow strips, a little late, so their ridges are a few pixels off there; this is not copied.
- **Front sides only** (`rs_cullmode` 0) for all city materials. **Patches and signs on the road** take the sun without an angle. **Billboards**: 0.7 * texture + 0.03. **Leaves and grass**: normals are not turned; grass does not depend on the direction of the sun.
- **Mask of small detail** (`detailedMapMask`, 171 materials): 95 cut-out materials have the mask and the gloss in the red channel and their own `g_hSpecularIntensity`. Detail by place in the world only on `roads/`, `terrain/`, `rooftop_*`, `trees/tree_branch_01`. 18 materials with `g_vec4TintColour1_Alpha` multiply by the vertex colour.
- **Texture filters**: MARP entries `ss_*`; sampler number at +4 (`fdb50002` colour, `f4266a21` second colour, `3f28495a` lines), value at +8. Trilinear without anisotropy by default. Car: GLOBAL_Chassis and GLOBAL_Glass anisotropy 8 and -1.0, Chassis_Simple 4 without mixing mipmaps, <car>_Chassis 8 without mixing, <car>_Lights 4.
- The picture is moved by half a pixel right and down (D3D9). `g_zbias` = 1 % closer in depth.
- **Car from outside**: only the outer mesh. The set with mask 8 of part 0 casts the shadow, without wheels. Ambient = 0.6 + 0.4*r of the light map, distant sun = 2*g.
- **Mean brightness**: logarithms at 640x360, then 128x128 down to 1x1, 5 points each time; weight of a point in 128x128 = 0.2^7 * 2^(common bits of x and y).
- Edges: FXAA; the game uses MLAA after the brightness curve.

## Pictures and moods

- **Night, rain, storm and snow in Original and Console** (the user's wish, 2026-12-27: "as if it had already been in the game"). The game has none of them, so nothing here is measured against it: made with the means of 2011. `Style::older` in `render.rs` holds the light, sky and haze; `light.comp` without TRACE adds street lamps, headlights, lit windows and a wet road that mirrors the last picture (`lit()`, `soaked()`); fewer and longer streaks of rain. A storm (added the same day) has darker light, thicker haze and lightning. No other times of day here.
  Works without ray tracing too (the light map tells where there is a roof). By day in dry weather nothing changes: `shots.py` 0.0000. Card at 2560x1440: day 2.28, night 2.49, rain 2.76, snow 2.68 ms. Drivers in cars are drawn only in Modern.
- **Console**: colour table, full grain and dark frame, as with "PostProcess Enable v1.5". A style of its own since 2026-12-27. **PS3, fine grain**: the same with a tenth of the grain. **PC as sold**: none of them.
- 19 moods read at the start from `moods.lua` and `SfxMisc.fchunk`. The sky of each comes from `moodgroups.lua` (`MOODS` in `media.rs`): "Coma" has "Dreamy", "ClearDay" has "ClearDay2".
- The sky is mixed with `vBlendingTargetColour`, multiplied by 2 to the power `SkyParameters_fDbgExposureControl` and made greyer by `saturationDesatScale` (0x595260 and the shader `Sky_PS`).
- Not used: shafts of light from the moods, the stronger vignette of "Awesome". It is not known when the game uses the `_NV` moods.

## Physics

The game is the reference. **After every change in `vehicle.rs` run `check game`** (1 s): it plays three recordings beat by beat with the whole state from the game, then stretches of 1.5 s, and checks the road under the wheels. Limits are in `LIMITS`. `check hits` checks hits against walls.
Formulas: `../physics/README.md`; functions have the same names in `vehicle.rs`. Added on 2026-12-26 from the game's code:
- **Engine torque** (0x8BEE70): a speeding engine leans the car, p512 is the direction of the shaft. Confirmed on recordings: the roll error (90 %) fell from 29.0 / 26.3 / 6.1 to 9.6 / 6.7 / 2.9 °/s².
- Clutch (p569, p570), balance in reverse and with the handbrake (p349, p350), soft ground (0x8B8110, p519-p521, p526). Read from the code; **the recordings do not check them**, because both recorded cars have default values here.
- **Wheels on the screen** (0x873B00, data from 0x874EA0; `carmodel.rs`): leaning steering axis (p585-p587), camber (front p588-p590, rear p591-p593), solid axle when the second number is negative, sideways bend of the tyre (p595). The game also lifts a leaning wheel, in some cars by 9 cm; this is left out because the wheel would hang above the road.

## Damage

Code: `damage.rs` (force, parts, hinges, falling off), `cars.rs` (`Panel`, `Bend`), `carmodel.rs` (`Model::dent`), `surface.glsl` (`scratch`). R repairs and puts the car on its wheels, T repairs and goes back to the start. Driving is not affected.
Without driving: `ReDSF.exe --shot p.png --car 62 --place 2 --look "2.2,-0.25" --hit "0.3,0.3,2.3,0,0,-1,22" --then 200 --hurt` (place and direction from the car, m/s).

**Read from `Driver.exe`** (not checked in the running game):
- Hit (0x89E9B0): nothing below 0.5 m/s; x = v · 0.074568 (1 at 30 mph), x² above 1; damage = 0.05 · x · 1.15 (not a car). From below and from the roof a factor down to 0.3 (0x8816A0). The car's sum is in 0x881A00, a wreck at 1.
- Share of parts (0x8858F0): reach = size of the car in the direction of the hit · (sum + 0.01) · p138 · 1.5 (glass · 1.5 more), falls as 1 − (distance / reach)², a part gets it 4 times. Each part has two numbers, right and left (0x89DCF0).
- Glass: 3 states of cracks at 0.15 / 0.3 / 0.6 of both sides together (0x89B070), one above the other in the texture, 0.25 each.
- States of parts (0x89DE20): 2 loose, 3 hanging, 4 fallen off. Bumpers and boot from the car's sum 0 / 0.4 / 0.75, bonnet 0.1 / 0.75 / 0.97; one hit raises the state by 1 (above 0.25) or 2 (above 0.6). Doors and wings only bend and fall off at 0.97.
- The dented shape, hinges and bodies of parts are in the cars' files (`lib/driversf-forza/research/damage.md`, `upvh.md`).

**Mine:** movement of loose parts, flight and rest of fallen ones (they do not hit the car or walls), mirrors and spoilers falling off, strength of scratches and colour of bare metal, one hit from several touching points at once.
**Unknown:** the car's factors at 0x3444, 0x344C, 0x3450, taken as 1.
**Missing:** dents from the game's sheet as normals (RGB of `00122b6db3fa1227`, flat = 126, 87, 255), dirt, engine smoke, effect on driving, a test in `check`.
**Not checked:** crashes in real driving, parts lying on the road, other cars, frame time at the moment of a hit.

## NVIDIA cards (written 2026-12-26, not tried on a real GeForce)

- Needs Vulkan 1.3 (GTX 900 and newer). Modern needs ray tracing; without it the picture is the original one. On a slow card: F9 or a scale of 50-67 %. Memory: about 2.1 GB at 720p and 2.5 GB at 1440p.
- Choice of card (`gpu.rs`): a separate one before a built-in one, with ray tracing, with the most memory. `DSF_GPU=nvidia` (a part of the name) forces another.
- **F3 on an RTX 50 is NVIDIA's DLSS 5**: `nr/` must hold only `dsf-dlss5-helper.exe` and `nvngx_dlssnr.dll` (from where: `mod/dsf-enhanced/docs/dlss5-dlaa.md`), without the OpenNR files.
- There is no DLSS upscaling, DLAA or Reflex. Anti-Lag 2 does nothing on a GeForce.
- Checked on an RX 9070 without AMD's extensions (`DSF_NO_AMD=1`) and with the profile `VP_LUNARG_desktop_baseline_2024`: 0 errors, same picture. The way of the picture to DLSS 5 and back (`DSF_NR_TONE=1`): mean difference 0.7 of 255.

## Build and code

- Rust without other people's libraries. `vk.rs` is made by `vk.py` from the SDK headers: run it after using a new `Vk…` name.
- The linker and libraries come from Visual Studio and the Windows SDK (Rust finds them itself). Shaders are compiled by `glslc` from the Vulkan SDK.
- The game's files: `pack.rs`, `map.rs`, `cars.rs`, `media.rs`, `data.rs`. Physics: `vehicle.rs`, `collision.rs`, `camera.rs`, `water.rs`, `damage.rs`.
- Picture: `gpu.rs` (Vulkan), `render.rs` (order of a frame, settings), `city.rs`, `carmodel.rs`, `smoke.rs`, `rain.rs`, `clouds.rs`, `sky.rs`, `hud.rs`, `menu.rs`, `icons.rs`, `relief.rs` (height of facades), `maps.rs` (roughness), `hd.rs`, `nr.rs`, `regen.rs`, `src/shaders/`. Films: `take.rs`, `film.rs`, `studio.rs`. `Frame` in `render.rs` must match `common.glsl`.
- A frame: a piece of the clouds → shapes → rays for shadows, bounced light and shafts → noise removal → light → glass, smoke, rain → edges and scale → DLSS 5 → camera effects → the game's picture → the frame in between → instruments.
- Without ray tracing (an older card or `DSF_NO_RAYS=1`) the original light works, with a plain spot as the car's shadow.

## Tests

- **"Not responding" after the start** (found through the log on 2026-12-27): a frame had room for 5 parts, but DLSS 5, FSR 4, a generated picture and the picture that waits for its turn need more (`quality=best`). The panic was hidden, because tidying up waited for the graphics card for ever. Now there are as many parts as needed (`Gpu::more`), and `check_window.py` also tries the best settings and a mistake made on purpose (`DSF_BREAK`).
  The first start of a new build loads for about 8 s instead of 1 s: the card's driver translates the shaders. **They are kept since 2026-12-27** (the user's wish; `Gpu::ready`, `keep`): `cache/shaders.bin` next to the program, about 1 MB, with a checksum; one of another card or a broken one is ignored. `DSF_CACHE`: another folder, `0`: none.
- `python ../test.py rust`: everything at once. The look: `python ../compare/shots.py`. Separately: `check.exe` (list in `src/bin/check.rs`), `python check_data.py 1` (the whole city and all cars), `cargo test --release --lib`.
- A picture without a window: `ReDSF.exe --shot file.png --place 2 --gas 1 --frames 120 --style "look=modern hour=night storm=1"`. Other options are at the end of `main.rs`: `--at x,z,heading`, `--look yaw,pitch` (radians, negative is up), `--every N` physics steps a frame, `--between file.png`.
- `python check_window.py`: tries the real window (menu, styles, quality, cars, free camera, mouse) beside the screen, with keys sent only to it; about 35 s, also a part of `test.py rust`. `--shot p.png --menu graphics` draws a page of the menu (main, graphics, more, cars, places, view, keys, about, fly, or the number of a make).
- **TAA** (`still.comp`): what comes out from behind the car or a closer thing starts anew (`hidden`), so nothing trails behind the car; the age of each pixel is in the alpha of the picture.
- **Lit windows** (`room` in `common.glsl`): the direction of a wall goes in steps of 5 degrees. Taken as it is, neighbouring pixels landed in different rooms and the windows flickered.
- `DSF_CHECK=1` with `VK_LAYER_PATH` on `Bin` of the SDK: Vulkan errors. `DSF_SHOW=1`-`6`: parts of the light (list in `light.comp`). `DSF_TIMES=1`: card times in the window's title. `DSF_BOLT=1`: a lightning that stays, seen towards heading 23°.

## Next

**On "kontynuuj" do these three** (the user's decision, 2026-12-27), in this order:
1. done 2026-12-27: the denoiser with a neural network (6.6). It is there, but measured worse than ours, so it is off ("Modern", "Neural denoiser")
2. done 2026-12-27: real material maps for walls and roads (6.2, "Modern", "Real materials"). The user's verdict is missing
3. done 2026-12-27: all models of the newest OpenNR (0.8.2) compared, see "DLSS 5", and the best one put into `nr/`. The mod's `opennr-test` still has the older one
4. done 2026-12-27, the user's wish of the same day: FSR 4 and the choice of frame generation. The user's verdict is missing
5. done 2026-12-27: "Best settings" (`quality=best`, `Style::best`: Modern at Max, FSR 4 edges, frame generation of FSR, DLSS 5 at 1.5) and "Keep these as the best" (`best.txt` next to the program). They are the user's settings now; the ones before are in `target/release/graphics-before-best.txt`
6. done 2026-12-27: films, replays, the editor and MCP `dsf-film`: `../film/README.md`. Next on the user's word: DaVinci Resolve

Before any download: say what, from where, how big and under which licence, and wait for the user's yes. Long work on the graphics card only in small batches and after asking (it crashed the driver once).

**Still waiting: the user's verdict** on the sounds, the traffic, the people and everything in point 1 (2026-12-27, nothing of it judged yet). Open question, asked on 2026-12-27 and not answered: should snow also be slippery? Now it only changes the look.

**After that (the user's plan for 2026-12-28): the graphics from point 6**, in its order. Written on 2026-12-27 except the neural upscaler (6.6) and dents on other cars (0.3). Next: the user's verdict on all of it. Original and Console must stay as they are.

0. **Missing in the traffic and the sounds** (the user asked on 2026-12-27 to write it down; after the graphics):
   1. done 2026-12-27: traffic lights that show who has green
   2. done 2026-12-27: drivers in the cars, Tanner in the player's
   3. dents and falling parts on other cars after a blow (`damage.rs` works only for the player's car)
   4. changing lanes and overtaking
   5. done 2026-12-27: headlights of other cars that light the road at night
   6. the long wait at the big crossing by the freeway, up to 87 s (`check roads`)
   7. the game's own animations of people (AGRA in `character_global.fchunk`), sitting and standing people
   8. sounds: sirens, horns of the player, reverb, tunnels, voices of people, missions; the game's model of wind
   9. ambience by the game's own zones instead of the guessed ones (`beat` in `sound.rs`)
1. **The user's verdict on Modern** (its new look of 2026-12-27 "like a game from 2027": rooms, paint, road, colours; rain, storm, night, the sea after its third rewrite, clouds) on snow, on Original and Console (F2) with their night, rain and snow, on Tanner's grip of the wheel, and on the menu, the levels of quality and the free camera. Which style a new person should start with: now it is Modern.
2. Driving: `../compare/README.md`, "Next".
3. **A wheel after damage** (reported by the user on 2026-12-26: it sticks out of the wheel arch after a hard front hit; again on 2026-12-27: "the wheel needs repairing, after damage it runs away in a strange way"). `Whole::points` in `carmodel.rs` moves only the body to the dented shape; wheels have no `bend`. First check in `Driver.exe` whether the game moves the wheel and whether it dents so much: at a sum of 0.51 the whole left front already has 1.00 here. Suspects: the factor of 4, the reach, the unknown factors.
   To see it: `ReDSF.exe --size 1600x900 --car 62 --place 2 --look "-1.57,-0.05" --hit "0.6,0.3,2.3,0,0,-1,40" --then 200 --hurt --shot p.png`.
4. **Try the other models of OpenNR (neural rendering on AMD) and choose the best one** (the user, 2026-12-27): the same views and the same strength, card time and picture side by side; also for the mod. Ask before downloading models.
5. **The user's roadmap** (2026-12-27, their order, from the easiest to the hardest):
   1. props that work and fall over (bollards, bins, lamp posts, phone boxes)
   2. ramps
   3. strange invisible walls, for example on the bridge
   4. traffic on the roads and pedestrians on the pavements (sources: `../FORMATS.md`, "Newer findings by others")
   5. boost and charge
   6. health of the car
   7. hints
   8. a slightly different colour of the speedometer
   9. a map that unfolds, and its repair: it differs from the game's, and so does its interface
   10. all animations of the game
   11. garages
   12. the whole interface
   13. missions
   14. the mission engine
   15. cutscenes
   16. a framework for mods
   17. badges (the user's word: "znaczki"; ask what they mean: collectible tokens or signs on the map)
   18. the whole story

6. **What the graphics still lacks** (the user asked on 2026-12-27; checked in the code, order suggested by Claude; on 2026-12-27 the user put it in the plan for the next day):
   1. done 2026-12-27: shadows from street lamps
   2. partly, 2026-12-27: relief of roads and walls close to the camera, from the game's pictures. Real material maps: done the same day, see "Real materials"
   3. done 2026-12-27: traffic, pedestrians, drivers
   4. done 2026-12-27: tyre marks, dust and drops on the car, leaves and paper
   5. written 2026-12-27: HDR, not seen on a screen
   6. the denoiser is done (off, see "Neural denoiser"). The upscaler and frame generation of FSR 4 are done too, see "Frame generation, FSR 4"
   7. dents: on other cars (0.3), the game's fine dents as normals and dirt (see "Damage"), the wheel after a front hit (3)
   8. indicators of the cars
   9. people: the game's own animations (0.7), hands of the driver that move along the rim in sharp turns
   10. props that fall over (5.1), colour of the speedometer and the map (5.8, 5.9): from the user's roadmap, but they are seen too

7. **The longer plan for the graphics: [`GRAPHICS.md`](GRAPHICS.md)** (added at the user's wish on 2026-12-27): ten subjects compared with the code, the order of steps, small gaps, the preset "Cinematic Ultra". It was written online the same day, before point 6 was done here: its steps 1, 4 and 5 and wind-blown leaves, wet paint and life in the city are (partly) finished. Read the state in point 6 first.

**Opinions from Discord** (2026-12-26, pasted by the user, about one forwarded picture): "devoid of any life or style", "I don't like how it looks now", "what's the point". One person does not want a remaster without a team of artists, or work with AI. Suggested by Claude, not decided by the user: start with the original look; say "a new engine for your own copy of the game" instead of "remaster"; ask for the same place in both and what looks worse.
