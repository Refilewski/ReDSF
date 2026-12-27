# The engine: Rust and Vulkan (resume here)

Driving around all of San Francisco as a normal Windows program. It reads the files of the user's game directly, nothing is exported.
How the game drives, its camera and instruments: `../physics/README.md`. File formats: `../FORMATS.md`. Comparison with the game: `../compare/README.md`.

**Start:** `..\play.bat` (builds the first time). **Build:** `build.ps1`, about 8 s, also with the window open: the window starts the new version in the same place. So only leave working versions built.

**Menu:** Esc or ~ (`menu.rs`). Everything is in it: style, quality, every effect, cars, places, the free camera, keys. Arrows, Enter and Esc, or the mouse. The game stands still meanwhile. There is no menu bar in the window any more.
**First screen and loading screen** (`Page::Start`, `Splash` in `menu.rs`, temporary, the user's wish of 2026-12-27): the program opens with ReDSF over the bay; `--resume` skips it. For a picture: `--menu start` or `--menu loading`.
**Keys:** listed in the menu under "Keys" (`KEYS` in `main.rs`). W S A D, space, C camera, **V free camera**, P paint, B body, R repair, T start, N record, Tab map, H instruments, F11 full screen.
F2 next style, F3 DLSS 5, F4 frame generation, F5 4x textures, F6 clouds, F7 next mood, F8 next colours (Modern), F9 ray-traced or baked light, F12 the same place in the real game, K dry → rain → storm, L next time of day (both only in Modern).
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

**Small pictures of the cars** (`icons.rs`): the game has none, so `dsf.exe --icons` takes them (150 cars, 22 s) into `car-icons-150.png` next to the program. The menu starts it by itself the first time. Badges of the makes come from the game's `vehicles_font`.

**Everything in one exe:** `DriverSF.exe` (3.37 GB, not in the repository): the program, 9 files of the game and 474 textures. Make it again with `build.ps1`, then `target\release\dsf.exe --pack DriverSF.exe`. Windows cannot start an exe over 4 GiB, so DLSS 5 (`nr/`, 1.2 GB) stays outside.
It has the game's data inside, so it is only for the user. Give others only the small `target\release\dsf.exe`: it asks for the folder of their game. Not checked on another computer.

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
| tests | `test.py rust`: 9 passed, 3 only measured, 0 failed. Four known worse numbers: times stuck 39 → 54, steps in a wall 0 → 1, kerbs 0.8 → 0.9 and 0.8 → 1.2 mm |
| Vulkan | validation layer: 0 errors in Original, rain and a night storm, with frame generation |

Speed at 2560x1440 on an RX 9070: about 150 fps standing still, measured before the rewrite of Modern. On 2026-12-27 the old and the new Modern took the same time side by side (card 11.3-12.2 and 12.0 ms), but another program was using the card, so the real number was not measured again.

**Not checked:** the user's verdict on the new Modern as a whole; Anti-Lag 2 and FreeSync (they switch on, the effect was not measured); a real NVIDIA or Intel card; a longer drive.

## The program alone

`python ../release.py` makes `target/ReDSF-<version>-windows.zip`: the exe, a note and the licences. The version is in `Cargo.toml`. Nothing of the game is inside; the script stops when it finds a trace of this computer.

- **Folder of the game** (`data.rs`): `DSF_GAME_DIR`, the remembered one (`game-folder.txt` next to the program), folders above the program, then Steam and Ubisoft Connect with a question, then a window to choose it, again until it is right. Later: menu, About. Test: `check_first_start.py`.
- **Discord** (`discord.rs`): the car, the style and the weather. **`APP` is empty, so it is off**: the user has to make an application on discord.com/developers, give its number and upload `docs/icon.png` there as "icon". Tried only with a stand-in for Discord (`check_window.py`).
- **Icon and version**: `build.ps1` (rc.exe) and `build.rs`, from `docs/icon.ico`; `docs/logo.py` draws it.

## Modern

The user's wish (2026-12-26): "a game that looks as it should in 2026", with rain, storms, night and a car that floats. Verdicts so far: "water too repetitive" (rewritten since), patches in the storm sky, a night in rain that was too dark and smears from frame generation (all three fixed 2026-12-27, not seen by the user yet).

**Rules:** keep the warm, hazy mood. Roads and pavements are dry in dry weather; they may be wet only in rain and storm. Effects must be visible from the chase camera.

| Part | Where | Notes |
|---|---|---|
| time of day | `sky.rs` | day, afternoon, golden, sunset, night (moon at 34°). A mood of the game changes it as much as it differs from the clear day |
| night | `light.comp`, `common.glsl`, `glow.*` | stars, street lamps from the city's objects (`map.rs` `lamps()`), headlights and tail lights (`own()`), lit windows (`room()`): only facade tiles that have real glass, 545 of 1024, chosen in `relief.rs` |
| windows | `room()` in `common.glsl` | rooms behind the glass, with walls, lamps, furniture and people; from afar an even colour |
| paint, road | `surface.glsl` | flakes and clear coat, chrome; used asphalt (`road()`: darker places, oil, cracks), dry |
| lamps in the air | `shaft.comp` | at night street lamps light up the haze and the rain |
| rain | `rain.rs`, `rain.*`, `wet()` in `light.comp` | drops, a film of water under the open sky, puddles where the ground is flat and low, streaks of lamps |
| storm | `Storm` in `render.rs`, `bolt()` | lightning with a direction and strength, wind, higher waves |
| sound | `sound.rs` | rain and thunder, synthesised; thunder comes later when it is far |
| sea | `water.rs`, `waves.glsl`, `sea.*`, `waves()` in `light.comp` | 10 long waves (`LONG`), the same in the picture and in the physics, plus 6 sizes of small ones. Foam, wake, rings of rain. Written again on 2026-12-27 after the user's verdict "it repeats terribly, the waves cross, from afar it looks very bad": all waves go with one wind (`WIND`, spread up to 35°), their tops are sharp (`exp(sin)`), and what is smaller than a pixel turns into roughness, so from afar there are patches of wind |
| floating | `Vehicle::float`, test `floats` | the car floats, rights itself and can be driven slowly (24 km/h after 10 s of throttle) |
| spray | `smoke.rs` `spray()` | behind the wheels in the wet |

- **Rain or storm, never both** (user's wish): `Style::flip`, `Style::read` and `weather()`; test `weather_and_power`. The storm wins when a file has both.
- **Clouds**: a map of the whole sky, 4096 × 1024, is drawn in 64 pieces, one a frame, and two finished maps fade into each other. The cost does not depend on the resolution. After a change of mood or place the whole map is made in one frame (about 30 ms by calculation).
  The patches in the storm came from here: a lightning changed the light while the pieces were being drawn. The pieces now always get the calm light (`steady` in `render.rs`), and the flash is added to the finished clouds in `heaven()`.
  A layer at 950-2300 m, wind, shadow on the city. How many and how dark: `set[2]` in `render.rs`; shape: `cloud` in `clouds.comp`. Ideas: A. Schneider 2015, M. Wrenninge 2013; the code is ours.
- **Night in rain** has its own brightness in `post.comp`, and low clouds give back the light of the city.
- The red light behind the car fades out under it; it used to end in a hard line across the road.

## Frame generation, DLSS 5, 4x textures

**Frame generation** (`scatter.comp`, `between.comp`, own): the picture halfway between two frames, from movement and depth. Instruments are drawn separately on both. It costs one frame of delay.
- Every pixel first says where it was half a frame ago (`scatter.comp`), which holds up for thin bars. Car numbers of the last frame are kept (`id_old`). Smoke is mixed by how much it covers. The edge of the car's shadow moves with the car, but not in rain or at night, where it cut out ragged patches.
- Against true frames of the same moment (4 cases, 1600x900): pixels that differ by more than 30 of 255: 0.5, 2.9, 1.2 and 1.4 % (before 0.7, 3.5, 1.2 and 1.4). Thin dark lines remain beside the bars of the bridge railing at 100 km/h.
- To try it: `--style "twice=1" --between m.png --shot r.png`; the true frame of the same moment needs half of `--every` and `twice=0`.

**DLSS 5** (`nr.rs`, `send.comp`, `tone.comp`): on a Radeon it is **OpenNR**, because NVIDIA's does not start there. The engine gives picture, depth and movement to `dsf-dlss5-helper.exe` (MIT, from dsf-enhanced), which runs the network and FSR 4.
- Files are in `nr/` (1.2 GB, not in the repository; another place: `DSF_NR_DIR`). The OpenNR libraries are unsigned and nobody has checked them. When something is missing or fails, the picture stays as it is and the window's title says why; log: `nr/helper.log`.
- **Strength** in the menu, 0.25x to 10x (`dlss5power` in the settings, `POWERS` in `render.rs`): how much of the network's change is kept. Checked at 100 % and 150 % (mean change 2.5 and 3.9 of 255). Lower values use the same formula but could not be checked, because the network serves **only one program at a time** and the user's window had it. Above 1x the change bends towards black and white instead of being cut off (`tone.comp`). Looked at: 1x, 3x and 10x; at 10x the edges of the car become ragged.
- At 2560x1440 the network takes 7 ms, about 10 ms with the transfer.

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
Without driving: `dsf.exe --shot p.png --car 62 --place 2 --look "2.2,-0.25" --hit "0.3,0.3,2.3,0,0,-1,22" --then 200 --hurt` (place and direction from the car, m/s).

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
- Picture: `gpu.rs` (Vulkan), `render.rs` (order of a frame, settings), `city.rs`, `carmodel.rs`, `smoke.rs`, `rain.rs`, `clouds.rs`, `sky.rs`, `hud.rs`, `menu.rs`, `icons.rs`, `relief.rs` (height of facades), `hd.rs`, `nr.rs`, `src/shaders/`. `Frame` in `render.rs` must match `common.glsl`.
- A frame: a piece of the clouds → shapes → rays for shadows, bounced light and shafts → noise removal → light → glass, smoke, rain → edges and scale → DLSS 5 → camera effects → the game's picture → the frame in between → instruments.
- Without ray tracing (an older card or `DSF_NO_RAYS=1`) the original light works, with a plain spot as the car's shadow.

## Tests

- `python ../test.py rust`: everything at once. The look: `python ../compare/shots.py`. Separately: `check.exe` (list in `src/bin/check.rs`), `python check_data.py 1` (the whole city and all cars), `cargo test --release --lib`.
- A picture without a window: `dsf.exe --shot file.png --place 2 --gas 1 --frames 120 --style "look=modern hour=night storm=1"`. Other options are at the end of `main.rs`: `--at x,z,heading`, `--look yaw,pitch` (radians, negative is up), `--every N` physics steps a frame, `--between file.png`.
- `python check_window.py`: tries the real window (menu, styles, quality, cars, free camera, mouse) beside the screen, with keys sent only to it; about 15 s, also a part of `test.py rust`. `--shot p.png --menu graphics` draws a page of the menu (main, graphics, more, cars, places, view, keys, about, fly, or the number of a make).
- **TAA** (`still.comp`): what comes out from behind the car or a closer thing starts anew (`hidden`), so nothing trails behind the car; the age of each pixel is in the alpha of the picture.
- **Lit windows** (`room` in `common.glsl`): the direction of a wall goes in steps of 5 degrees. Taken as it is, neighbouring pixels landed in different rooms and the windows flickered.
- `DSF_CHECK=1` with `VK_LAYER_PATH` on `Bin` of the SDK: Vulkan errors. `DSF_SHOW=1`-`6`: parts of the light (list in `light.comp`). `DSF_TIMES=1`: card times in the window's title. `DSF_BOLT=1`: a lightning that stays, seen towards heading 23°.

## Next

**Start here (the user's plan for 2026-12-28): the graphics from point 6**, in its order. First the shadows from street lamps: `lamps()` in `src/shaders/common.glsl`, called from `light.comp`, `bounce.comp`, `trace.glsl` and `shaft.comp`. Measure the card's time before and after (Modern, Max, 1440p, street: 11.5 ms by day; measure the night first), look at the scenes `all-night`, `all-rain` and `night-*` of `../compare/gallery.txt`, then run `../compare/shots.py`. Original and Console must stay as they are.
**After the lamps: sound, point 8** (the user, 2026-12-27), and only then the rest of the graphics.

1. **The user's verdict on Modern** (its new look of 2026-12-27 "like a game from 2027": rooms, paint, road, colours; rain, storm, night, the sea after its third rewrite, clouds) and on Original and Console (F2), and on the menu, the levels of quality and the free camera. Which style a new person should start with: now it is Modern.
2. Driving: `../compare/README.md`, "Next".
3. **A wheel after damage** (reported by the user on 2026-12-26: it sticks out of the wheel arch after a hard front hit; again on 2026-12-27: "the wheel needs repairing, after damage it runs away in a strange way"). `Whole::points` in `carmodel.rs` moves only the body to the dented shape; wheels have no `bend`. First check in `Driver.exe` whether the game moves the wheel and whether it dents so much: at a sum of 0.51 the whole left front already has 1.00 here. Suspects: the factor of 4, the reach, the unknown factors.
   To see it: `dsf.exe --size 1600x900 --car 62 --place 2 --look "-1.57,-0.05" --hit "0.6,0.3,2.3,0,0,-1,40" --then 200 --hurt --shot p.png`.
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
   1. shadows from street lamps: `lamps()` in `common.glsl` adds up the lamps without a shadow ray, so at night nothing stands in their way. Rays to a few chosen lamps in each pixel (the idea of ReSTIR) and the denoiser that is already there
   2. real material maps: roughness, normals and height are worked out from the game's pictures; better ones would show most on roads and walls close to the car
   3. life: traffic, pedestrians, a driver (roadmap, point 4)
   4. traces: tyre marks that stay, dirt and drops on the car, leaves and litter in the wind
   5. HDR: the picture for the screen is 8-bit (`gpu.rs`), although the engine calculates in a wider range
   6. a denoiser and an upscaler with a neural network in place of our own, for quieter reflections and light

7. **The longer plan for the graphics: [`GRAPHICS.md`](GRAPHICS.md)** (added at the user's wish on 2026-12-27): ten subjects compared with the code, the order of steps, small gaps, the preset "Cinematic Ultra". It starts with the same step as point 6 (lamps) and goes on from there.

8. **Sound** (the user, 2026-12-27: after the shadows from street lamps). Now there is only rain and thunder in Modern, made from noise (`sound.rs`: mono, 22 kHz, `winmm.dll`); a dry day is silent.
   What is known comes from someone else's notes, `../lib/driversf-forza/research/engine-sound.md` (MIT); **not checked on our files**:
   - Each car has its own sounds in its spool, `NONR/VSRT`: `VSVH` (numbers of the car's sound events and the range of revolutions) and `SBAK` (a Wwise bank, version 48). The loops are IMA ADPCM, mono, 32 kHz. Set A is the engine, set B the exhaust, in most cars 8 loops each, for example at 921 to 6051 rpm; they are mixed and their pitch moved by `vehicle_rpm`, their tone by `vehicle_engineload`. The notes also have the formula from the physics' revolutions to those of the sound.
   - 19 cars have the game's own "granular" sound instead (`GRBK`).
   - Tyres, wind and other shared sounds are in other banks, probably those of `WWiseDefault.pck` (also version 48; to be checked).
   - Its author has a parser and a decoder for these banks, but they are not in our cut-down copy. Fetching it needs the user's consent; the notes are enough to write our own.

   Steps:
   1. a player for many sounds at once: stereo, 48 kHz, direction and distance, volumes in the menu, silence when the window is not in front. Rain and thunder go through it
   2. the engine and exhaust of one car (Challenger) from the user's files, driven by `rpm` and `Input::gas`; then the other cars, the 19 granular ones last
   3. tyres: squeal and rolling from `Wheel::slip`, `slide`, `touch` and the kind of ground; wind from the speed
   4. gears, backfire, handbrake, hits, scraping, glass (`damage.rs`), horn
   5. the city, the sea, sounds of the menu. Music and speech belong to the missions
   Original and Console get the game's sounds as they are; compare by ear with the running game, same car and same revolutions. No sound of the game goes into the repository.

**Opinions from Discord** (2026-12-26, pasted by the user, about one forwarded picture): "devoid of any life or style", "I don't like how it looks now", "what's the point". One person does not want a remaster without a team of artists, or work with AI. Suggested by Claude, not decided by the user: start with the original look; say "a new engine for your own copy of the game" instead of "remaster"; ask for the same place in both and what looks worse.
