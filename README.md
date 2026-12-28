<img src="docs/logo-long.png" alt="ReDriver San Francisco" width="560">

Two separate fan projects around the PC version of Driver: San Francisco (2011, patch 1.04):

- **[rebase/](rebase/)**: a new engine in Rust and Vulkan that reads the files of your own copy of the game. This page is mostly about it.
- **[mod/](mod/)**: a graphics mod for the original game on AMD cards.

You can drive all 150 cars around the whole city, with traffic, pedestrians, police, damage, the game's sounds and its music, buy its garages and collect its film tokens. **There are no missions and no story.** It is an experiment, not a replacement for the game. The engine is free for your own use, but it is not open source ([licence](#licence)).

Most of the code and of this page was written by an AI (Claude) that I direct. Where this page says that something matches the game, it was measured against the running game; the numbers, the method and [what was not checked](#what-does-not-work) are below.

**[Discord](https://discord.gg/GfZVqTF85T)**: bugs, what is not like the game, screenshots of the original interface that we miss, and what we have read out of its files.

[![A film on YouTube: one drive, Original on the left of the line, Modern on the right](rebase/compare/images/film.jpg)](https://youtu.be/LpmWz4ZcPQc)

Film (91 s, YouTube): day, night, rain, storm and snow, first in Original, then the same drive with a line that goes over to Modern. The program drives. The film was edited: blended frames, more contrast, colour and glow, the shots in Original alone brightened a little, and DLSS 5 and FSR 4 on in Modern.

![Four places: the game from 2011, the look Original and the look Modern](rebase/compare/images/looks.jpg)

Left: the real game. Middle: the engine set to **Original**, which is meant to be the same picture. Right: **Modern**, which is meant to be different: ray-traced light, another sky, another time of day. If you like the art of 2011, use Original (in the menu under Graphics). Apart from the film, no picture here is retouched, and none went through DLSS or another neural network. The same views with a line to drag: download [slider.html](rebase/compare/slider.html).

## How the game works inside

Things found on the way, in the files, in `Driver.exe` and in the running game. File layouts are in [FORMATS.md](rebase/FORMATS.md), forces and memory addresses in [physics/README.md](rebase/physics/README.md).

**Picture**

![One picture of the game taken apart into four steps](rebase/compare/images/layers.jpg)

- Most of the light is not worked out while you play. Buildings carry it in the colours of their vertices, blocks in a texture of 512 × 512, and the ground in one picture of 528 × 528 from above for every 600 m. Real shadows are drawn only up to 42-60 m from the camera and then fade into the stored ones.
- How far a tall building may throw its shadow is a table in `shadows.lua`: 20 × 20 fields over the city, 150 m in most of them, up to 425 m downtown. Without that table the road under the high bridge comes out wrong.
- Every facade in the city comes from one texture of 4096 × 4096 with 1024 tiles.
- The water of the bay is one photograph of the bottom, laid once over the whole bay. The waves are two maps, 10 m and 167 m wide, that drift over it.
- The automatic exposure takes the mean brightness of the picture in a few steps, five points at a time, and does not weigh them evenly. Some spots of the screen count far more than others, so the same street can come out a little brighter or darker when you turn by a few degrees.
- The PC version was released without the last step of the console picture: colour tables, film grain and a dark frame. They are still in its files. The look **Console** puts them back.
- The game has 19 moods, each with its own light, sky, haze and colours. The story is told in "Coma" (warm sepia); free driving uses "ClearDay".

**Driving**

- Forces are worked out 25 times a second. The speed then changes in one jump, and the car goes in a straight line until the next beat.
- The load on a wheel does not change its grip until the wheel is nearly in the air. There is one tyre formula for throttle, brake and turning.
- A hidden assist helps you to counter-steer, with its own threshold and strength for each car.
- The front wheels follow the path of the front axle, not only your steering: let go of the keys in a slide and the car counter-steers by itself.
- Below 2.24 m/s a tyre grips one beat late. Without that beat the wheels never break loose, and 0-100 km/h takes 7.1 s instead of 4.3.
- In a hard hit the car does not bounce at all, and one blow adds at most 0.35 rad/s of spin (measured on 101 recorded hits, not found in the code).

**Files**

- The scripts are 1598 compiled Lua 5.1 files, still with names and line numbers.
- The voices of the engines are cut into grains of two turns of the crankshaft (19 cars) or are loops (the rest). The music is Vorbis without its headers; the 598 codebooks needed to read it are inside `Driver.exe`.
- The start configuration names the files of the city, the road data and the skies, and it has an entry for a second city, "City Art Dev". Those files are not in the released game.

## How close Original is

The same car is put in the same place in both programs (within 1 mm), the game's time is stopped, its frame is read from the graphics card, and the engine draws the same view. Then the pictures are subtracted. How it works: [compare/README.md](rebase/compare/README.md).

| Compared with the clean game | Result |
|---|---|
| Picture, 24 places | mean difference per pixel 0.010 (median; 0 is the same, 1 is black against white); the worst place 0.050 |
| Picture, 19 moods | 0.003-0.008 |
| Ground under the wheels, 47.8 thousand spots | none missing, height within 0.5 mm (median) |
| Engine, gears, springs, brakes, 12 thousand recorded beats | within a fraction of a per mille |
| Tyres and rotation, the same recordings | about 2 % |

![Five places: the game, the engine, the difference; grey means the same](rebase/compare/images/places.jpg)

The rest is mostly leaves, drifting clouds and exhaust smoke. More pictures: [the bay and two more places](rebase/compare/images/tour.jpg), [the two worst places](rebase/compare/images/worst.jpg), [the moods](rebase/compare/images/moods.jpg), [Console](rebase/compare/images/console.jpg).

Driving with the same controls in both, from the same spot, Dodge Challenger:

![Speed and path in four tests](rebase/compare/images/driving.png)

| Test | Distance | Apart at the end |
|---|---|---|
| Throttle, brake and reverse, 7 s | 89 m | 1.6 m |
| Throttle and full lock into a wall, 6 s | 70 m | 0.7 m |
| Handbrake turn into a wall, 6 s | 68 m | 0.9 m |
| Slalom that scrapes a wall, 7 s | 143 m | 5.1 m |

## What is not from the game

![Modern by day, at golden hour, at night and at sunset; traffic; a damaged car](rebase/compare/images/modern.jpg)

- **Modern**: light, shadows and reflections from ray tracing, clouds with volume, five times of day, waves that carry the car. The colours of walls and roads are the game's; its files have no height or roughness of surfaces, so the depth of walls is worked out from their pictures, and roughness comes from ambientCG.
- **Night, rain, storm and snow** in every look. The game has none of them, so there is nothing to compare them with. In Original and Console they are made with the means of 2011, without rays:

![Night, rain, storm and snow in Original and in Modern](rebase/compare/images/weather.jpg)

- **Traffic**: the roads, lanes, car models and people are the game's. How they drive and walk is ours.
- **Police**: patrol cars in the traffic, and a chase after you hit one. When it begins and ends follows the game's scripts; how the cars find their way, steer and ram is ours.
- **Shift** from above the city into another car, from 6 m to 3.5 km up. The heights and angles were measured in the running game, and how the camera moves was read from its program. Flying up and down and the light on the chosen car are ours.
- **Speed, badges, state of the car, boost bar and the signs in Shift** are played from the game's own interface files, with their animations. The hints and the look of the menus are ours.
- **Mods**: folders with textures, driving and places, switched in the menu ([MODS.md](rebase/engine/MODS.md)).
- **Optional**: FSR 4 and frame generation with AMD's libraries, DLSS 5 through OpenNR, NVIDIA's denoiser NRD, DLSS. None of these files are in the repository, and the engine works without them. NRD was measured against a reference and is worse than the engine's own denoiser (mean error 2.2 against 1.35 of 255 while driving), so it is off unless you choose it.

## What does not work

- No missions. The original script of the first mission runs to its end, but separately and without graphics ([missions/](rebase/missions/)).
- Sliding along a wall costs less speed than in the game.
- Police: no barricades, no helicopter, no voices; speeding is not noticed, and being caught costs nothing. In our test 42 of 48 chases reached the player. Nobody uses the horn.
- Tyre smoke ends in a hard line on the road in Original and Console.
- The map has no challenges and activities on it, and the pause menu and the hints are not the game's.
- Garages have no upgrades. The film tokens only pay money; the challenges behind them are missing.
- In Shift, the sea in Original shows squares of different brightness from high up.
- Nothing online. Money, garages and tokens are kept, but there is only one save.

Not checked:

- **What is new in 0.1.2**: police, the map, garages, tokens, dents, mods, the new Shift and the interface pass their automatic tests and were looked at in pictures, but nobody has played with them for long.
- **NVIDIA and Intel cards.** The engine asks for nothing that belongs to one maker, but it has only run on Radeons and on the software driver of Linux. DLSS is written and has never been seen working: here it could only be tried that a Radeon refuses it.
- **Linux on a real graphics card.** It runs in Debian under WSL, where the processor draws: the pictures are nearly the same as on Windows, except for white dots on the road that may come from that driver.
- **ARM64 and macOS.** The programs are built on GitHub's machines and pass the tests that need no game there, but nobody has driven with one. The one for macOS is not among the downloads, and it would have no ray tracing.
- Steering wheels, keyboards with Hall switches and most pads: written, never tried with a real one.
- Driving against the game in cars other than the Challenger, and the picture in motion (all comparisons were made standing still).

## Planned

Nothing of this is there yet, and there are no dates. The whole list: [TODO.md](TODO.md).

- Changing keys in the menu, the driver's eyes and a mirror, very wide screens, music of your own from a folder.
- Cars from Forza Horizon 2 (Xbox One), added in the menu from the unpacked files of your own copy. No files of Forza will be in the repository or in a release.
- Better surfaces for Modern, made in Blender. Original and Console stay as they are.
- Upgrades in the garages, then missions; driving together over the network last.

## Start

You need Windows (Linux: see below), your own PC copy of the game and a card with Vulkan 1.3; Modern also needs ray tracing. The engine only reads the game's folder.

| | Minimum: Original, quality Potato or Low, 1280 × 720 to 1920 × 1080 | Recommended: Modern, quality High, 2560 × 1440 |
|---|---|---|
| System | Windows 10, 64-bit | Windows 11 |
| Processor | 4 cores | 6 to 8 newer cores |
| Memory | 8 GB | 16 GB |
| Graphics card | Vulkan 1.3 and 2 GB: GeForce GTX 900, Radeon RX 400, Intel Arc, or the one inside a newer processor | ray tracing and 8 GB: Radeon RX 6700 XT, GeForce RTX 3070 or better |
| Disk | 11 GB for the game's files, 80 MB for the engine (59 MB of it is NVIDIA's DLSS) | the same |

Only two cards were measured, both in one computer with a Ryzen 7 9800X3D and Windows 11: an RX 9070, and the small one inside the processor, which draws Original on Potato at 1280 × 720 in 9.6 ms (about 100 fps) and Modern in 37 ms (27 fps). Everything else in the table is an estimate.

**Ready program:** from [Releases](https://github.com/Refilewski/ReDSF/releases). The newest is 0.1.2:

| File | Tried? |
|---|---|
| windows-x64 | yes, on a Radeon RX 9070 and the small card inside a Ryzen |
| linux-x64 | only in Debian under WSL, without a real graphics card |
| windows-arm64, linux-arm64 | only the tests without the game, on GitHub's machines |

AMD's FSR 4 and OpenNR (DLSS 5) are not in it; without them the engine uses its own scaling and frame generation. NVIDIA's DLSS (`nvngx_dlss.dll`) is in the package for Windows x64; nobody has seen it work yet. If you have a GeForce, an Intel card, Linux or an ARM64 computer, please write whether it works, on [GitHub](https://github.com/Refilewski/ReDSF/issues) or [Discord](https://discord.gg/GfZVqTF85T); the folder `logs` beside the program helps a lot.

**From the source on Windows:** install [Rust](https://rustup.rs), the [Vulkan SDK](https://vulkan.lunarg.com), Visual Studio with C++ and the Windows SDK, put the game in `Driver San Francisco/` and run `rebase/play.bat`.
**On Linux:** Rust, a C compiler, SDL3 and a new `glslc` (from the Vulkan SDK; the one of Ubuntu 24.04 is too old), then `cargo build --release --locked` in `rebase/engine`. The program asks for the folder of the game, or takes it from `DSF_GAME_DIR`.

Keys: W S A D drive, Space handbrake, Left Ctrl boost, Left Alt ram (hold, let go), Left Shift leaves the car to fly over the city and take another one, Tab (held) the map, the key above Tab a hint, B camera, the mouse and the arrows look round, **Esc menu** (everything else is there, and it lists all keys). Pads work with the game's own buttons, tried so far only with a PlayStation 4 pad being recognised. Gears by hand, steering wheels, a photo mode and a film editor are in the menu too.

On an RX 9070 at 2560 × 1440 a frame takes the card 1.3 to 9.9 ms in Original and 3.3 to 11.5 ms in Modern, depending on the quality.

## The mod

It works inside the original game and shares nothing with the engine. It is built on [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) and was made for an RX 9070: FSR 4, ambient occlusion and bounced light, reflections on glass and paint, depth of facades, less grain, and a menu in the game (Insert). Building and installing: [mod/CLAUDE.md](mod/CLAUDE.md).

## The code

| Folder | What is in it |
|---|---|
| [rebase/engine](rebase/engine/) | the engine: Rust, Vulkan 1.3, GLSL. The window, questions of the system, pads and (outside Windows) sound go through other people's libraries, the rest is its own |
| [rebase/compare](rebase/compare/) | runs the game and the engine side by side and measures the difference |
| [rebase/physics](rebase/physics/) | records the forces of the running game; notes on how it drives |
| [rebase/missions](rebase/missions/) | runs the game's mission scripts without an engine |
| [mod/dsf-enhanced](mod/dsf-enhanced/), [mod/tools](mod/tools/) | the code of the mod, its installer and texture tools |

`python tools/dev.py` shows the state of everything and `python rebase/test.py` runs the tests that do not need the game running (about two minutes).

## Credits

| Project | Used for | Licence |
|---|---|---|
| [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) by xob0t | the base of the mod, the parser of the city | MIT |
| [driversf-forza](https://github.com/xob0t/driversf-forza) by xob0t | parsers and documentation of the cars, their sounds and the traffic | MIT |
| [ambientCG](https://ambientcg.com) | roughness of roads and walls in Modern | CC0 1.0 |
| [Lua 5.1.2](https://www.lua.org) | running the game's scripts | MIT |
| [winit](https://github.com/rust-windowing/winit) | window, keys, mouse | Apache 2.0 |
| [rfd](https://github.com/PolyMeilex/rfd) | the system's questions and folder windows | MIT |
| [SDL3](https://github.com/libsdl-org/SDL) | pads, wheels, sound on Linux | zlib |
| [NRD](https://github.com/NVIDIA-RTX/NRD) and [DLSS](https://github.com/NVIDIA/DLSS) by NVIDIA | an optional denoiser; optional scaling on GeForce RTX | NVIDIA RTX SDKs, not in the repository |

## Licence

The engine (`rebase/`) has [a licence of its own](rebase/LICENSE.md), which is not open source: you may download and change it for yourself and propose changes, but not publish it, use it commercially or use its code for anything else. It may change. The mod is under the [MIT licence](mod/dsf-enhanced/LICENSE), and the projects above keep theirs.

A fan project, not connected with Ubisoft. The repository has no files of the game, only pictures for comparison; the logos are drawn from scratch. ReDSF is free; if you want to support it, there is a [Ko-fi](https://ko-fi.com/refilewski).
