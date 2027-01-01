<p align="center">
  <img src="docs/readme/header.svg" alt="ReDriver San Francisco (ReDSF): a new engine for the files of Driver: San Francisco, in Rust and Vulkan" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/Refilewski/ReDSF/releases"><img src="https://img.shields.io/badge/Download%200.2.0%20alpha-F08A1D?style=for-the-badge&logo=github&logoColor=white" alt="Download 0.2.0 alpha" /></a>
  <a href="https://discord.gg/GfZVqTF85T"><img src="https://img.shields.io/badge/Discord-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="https://youtu.be/LpmWz4ZcPQc"><img src="https://img.shields.io/badge/Film-FF0033?style=for-the-badge&logo=youtube&logoColor=white" alt="Film on YouTube" /></a>
  <a href="https://ko-fi.com/refilewski"><img src="https://img.shields.io/badge/Ko--fi-2A6674?style=for-the-badge&logo=kofi&logoColor=white" alt="Ko-fi" /></a>
</p>

<br />

**ReDSF** is a fan project around the PC version of Driver: San Francisco (2011, patch 1.04): a new engine that drives around its whole city with the files of your own copy of the game. **[For players](#-the-same-place-three-times)** comes first, **[for developers](#-how-close-original-is)** further down.

- 🌉 &nbsp;Drive **all 150 cars** around the **whole city**, with traffic, people, police, damage, the game's sounds and its music
- 🎯 &nbsp;**Original** is meant to be the same picture and the same driving as in 2011, and is [measured against the running game](#-how-close-original-is)
- 🌅 &nbsp;**Modern** is meant to be different: ray-traced light, another sky, night, rain, storm and snow
- 🐧 &nbsp;Windows and **Linux**: tested on Linux with **Intel integrated graphics** (HD Graphics 630), and on Windows with Radeon and GeForce
- 🎬 &nbsp;**The story has begun**: its first 3 missions with their films, 9 of the 50 activities and all 80 dares, run by the game's own scripts
- 🚧 &nbsp;**62 missions are still missing.** It is an experiment, not a replacement for the game
- 🤖 &nbsp;Most of the code and of this page was written by an AI (Claude) that I direct
- 🔒 &nbsp;Free for your own use. The source is public so that you can **help with repairs and features**, but it is not open source ([why](#-licence))

[![Film on YouTube: one drive, Original on the left of the line, Modern on the right](rebase/compare/images/film.jpg)](https://youtu.be/LpmWz4ZcPQc)

<sub>Film, 91 s: day, night, rain, storm and snow, first in Original, then the same drive with a line that goes over to Modern. The program drives. The film was edited: blended frames, more contrast, colour and glow, the shots in Original alone brightened a little, and DLSS 5 and FSR 4 on in Modern.</sub>

## ✦ New in 0.2.0 alpha

An alpha: much of it is new since 0.1.9 and was tested by programs, not by people who played for long.

- **Story**: the first three missions, locked districts with their pink barriers. Free driving is always the whole city
- **Police**: they come fast, pass, cut you off and stop around you; the game's own words on the screen, caught and escaped as in its scripts
- **Mirrors** that show the street behind in Modern, with the lamps and beacons of the cars there
- **Modern**: photographed ground, blades of grass, headlights that come on in tunnels, police lights on the walls. Wipers move in the rain in every look, and in Modern the drops on a car run down its glass and sides
- **Traffic**: drivers use the horn for the game's reasons and go round a car that stands; people walk round it too
- **Beyond the original**, all off until you turn them on: police levels, roadblocks, a helicopter that runs out of fuel, the hidden ASYM Desanne in traffic, fuller streets with boats, sea lions and birds
- **Interface**: instruments for activities and the story in Modern, and panels, buttons and menus for [scripts of mods](docs/SDK.md)

## ✦ The same place, three times

![Four places: the game from 2011, the look Original and the look Modern](rebase/compare/images/looks.jpg)

Left: the real game. Middle: **Original**. Right: **Modern**. If you like the art of 2011, use Original (in the menu under Settings, Graphics). Apart from the film, no picture on this page is retouched, and none went through DLSS or another neural network. The same views with a line to drag: download [slider.html](rebase/compare/slider.html).

## ✦ Download and start

You need Windows (Linux: see below), your own PC copy of the game and a card with Vulkan 1.2 or newer; Modern also needs ray tracing. The engine only reads the game's folder.

1. Take the file for your system from [Releases](https://github.com/Refilewski/ReDSF/releases) (now 0.2.0 alpha) and unpack all of it into a folder of its own.
2. Start ReDSF. If it does not find the game by itself, choose the folder with `Driver.exe`.
3. Enter: drive. Esc: menu.

From 0.1.4 on ReDSF asks GitHub at a start whether there is a newer version, and downloads it only after your yes. 0.1.3 and older have to be replaced by hand.

**What it was driven on:**

| System | Graphics card | How it ran | Version |
|---|---|---|---|
| **Linux x64**, laptop | **Intel HD Graphics 630, integrated** | **25 fps** in Original, quality Potato, 1920 × 1080, 2 minutes | 0.1.3 |
| Windows x64 | GeForce RTX 4080 | 90 fps in Modern with ray tracing, 2560 × 1440, 18 minutes | 0.1.3 |
| Windows x64 | Radeon RX 9070, and the small card inside a Ryzen | the computer it is made on, times below | 0.1.7 |

Windows on ARM64 is in the downloads too, but nobody has started it yet. For Linux on ARM64, 0.1.6 is the newest download. **macOS has no download**: I have no Mac to build it on. You can build it from the source.

AMD's FSR 4 and OpenNR (DLSS 5) are not in it; without them the engine uses its own scaling and frame generation. NVIDIA's DLSS (`nvngx_dlss.dll`) is in the package for Windows x64. Whatever computer you have, please write how it runs, on [GitHub](https://github.com/Refilewski/ReDSF/issues) or [Discord](https://discord.gg/GfZVqTF85T); the folder `logs` beside the program helps a lot. At the first start ReDSF asks whether it may send crash reports and a few numbers; without a yes it sends nothing ([what exactly](docs/telemetry.md)).

| Keys | |
|---|---|
| W S A D, Space | drive, handbrake |
| Left Ctrl, Left Alt | boost, ram (hold, let go) |
| Left Shift | leaves the car to fly over the city and take another one |
| Tab (held), the key above Tab | the map, a hint |
| B, mouse, arrows | camera, looking round |
| **Esc** | **menu: everything else, and a list of all keys** |

Pads work with the game's own buttons, tried so far only with a PlayStation 4 pad being recognised.

<details>
<summary><b>What computer, how fast</b></summary>

| | Minimum: Original, quality Potato or Low, 1280 × 720 to 1920 × 1080 | Recommended: Modern, quality High, 2560 × 1440 |
|---|---|---|
| System | Windows 10, 64-bit | Windows 11 |
| Processor | 4 cores | 6 to 8 newer cores |
| Memory | 8 GB | 16 GB |
| Graphics card | Vulkan 1.2 or newer and 2 GB: GeForce GTX 900, Radeon RX 400, Intel Arc, or the one inside a newer processor | ray tracing and 8 GB: Radeon RX 6700 XT, GeForce RTX 3070 or better |
| Disk | 11 GB for the game's files, 80 MB for the engine (59 MB of it is NVIDIA's DLSS) | the same |

Not supported: Windows 7 and 8, 32-bit Windows, cards without Vulkan 1.2 (on Windows GeForce GTX 600 and 700 and Radeon HD are likely too old), phones with a Mali or PowerVR chip. ReDSF says at the start when the driver is too old, and why a card cannot run it. A new driver from the maker is the first thing to try.

Only two cards were measured, both in one computer with a Ryzen 7 9800X3D and Windows 11; everything else in the table is an estimate.

Time of the card for one frame on an RX 9070 at 2560 × 1440, driving through an empty street by day, FSR 4 on in Modern from Low, without DLSS 5 (28 December 2026; 16.7 ms is 60 fps):

| ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Original | 0.6 | 1.2 | 1.6 | 2.1 | 3.4 | 6.8 |
| Modern | 2.0 | 3.8 | 5.0 | 6.4 | 10.3 | 20.7 |

Traffic, people, night and rain cost more. The small card inside the processor draws Original on Potato at 1280 × 720 in 7.6 ms and Modern in 32 ms.

</details>

## ✦ Done and to do

<p>
  <a href="docs/DONE.md"><img src="docs/readme/done.svg" alt="Done from the real game: the whole list is in DONE.md" width="49%" /></a>
  <a href="docs/TODO.md"><img src="docs/readme/todo.svg" alt="Still to do from the real game: the whole list is in TODO.md" width="49%" /></a>
</p>

| | There already | Missing |
|---|---|---|
| **City and light** | everything to the horizon, 19 moods, the picture of the consoles | leaves and thin wires far away differ a little |
| **Driving** | tyres, engine, gears, brakes, springs, blows, boost, ram | along a wall the car turns a little less than in the game |
| **Damage** | dents, glass, parts that hang and fall off, 335 pieces of things on the street | scratches, some springs of doors and lids are ours |
| **Cameras** | behind, bonnet, bumper, the driver's eyes, Shift | replay |
| **Traffic and people** | roads, lanes, models, speeds, walks and jumps aside from the game; how many people walk at each place | how drivers follow, overtake and cross is ours |
| **Police** | when a chase begins and ends | roadblocks of the missions, voices, a price for being caught; finding the way is ours |
| **Interface** | speed, badges, boost bar, small map, signs of Shift, with the game's animations | main menu, pause menu, large map |
| **City life** | 130 film tokens, 10 garages, money for driving well, 76 songs | the challenges behind the tokens and in the garages; the garages were read from the files and not measured beside the game |
| **Missions** | the first 3 with their films, 9 activities and all 80 dares, run by the game's own scripts; of the dares only the force of a hit was compared with the running game, the missions not at all | 62 missions and tutorials, 36 challenges, 41 activities |
| **Several players** | nothing | split screen, 11 modes online |

After that come things the original never had: very wide screens, your own music, better surfaces for Modern. No dates.

## ✦ What is not from the game

![Modern by day, at golden hour, at night and at sunset; traffic; a damaged car](rebase/compare/images/modern.jpg)

- **Modern**: light, shadows and reflections from ray tracing, clouds with volume, five times of day, waves that carry the car. The colours of walls and roads are the game's; its files have no height or roughness of surfaces, so the depth of walls is worked out from their pictures, and roughness comes from ambientCG. Grass, earth and rock are photographs of Poly Haven.
- **Night, rain, storm and snow** in every look. The game has none of them, so there is nothing to compare them with. In Original and Console they are made with the means of 2011, without rays:

![Night, rain, storm and snow in Original and in Modern](rebase/compare/images/weather.jpg)

- **Beyond the original**: a page of the menu under Mods with switches, for example a mouse that also moves the camera up and down, a police helicopter, or fuller streets. All are off until you turn them on.
- **Updates** from GitHub, asked for at the start.
- **Menu, texts of the hints, photo mode, film editor**, gears by hand, steering wheels.
- **Mods**: folders with textures, driving and places, switched in the menu ([how](docs/MODS.md)). Cars out of your own copies of Assetto Corsa, BeamNG.drive, Forza Horizon 2 and car mods for GTA V are made by a program of its own, [uni-ReDSF](https://github.com/Refilewski/UNI-ReDSF).
- **Optional**: FSR 4 and frame generation with AMD's libraries, DLSS 5 through OpenNR, NVIDIA's denoiser NRD, DLSS. None of these files are in the repository, and the engine works without them. NRD was measured against a reference and is worse than the engine's own denoiser (mean error 2.2 against 1.35 of 255 while driving), so it is off unless you choose it.

## ✦ What is wrong and what nobody checked

Known mistakes:

- In Shift the camera does not go lower under bridges and decks, as the game's does; from high up the sea in Original shows squares of different brightness.
- The jump off the ramp truck was up to 0.7 m too low at full speed. Blows were changed in 0.1.6, and this jump was not measured again.
- Tyre smoke ends in a hard line on the road in Original and Console.
- On a laptop with an RTX 3050 under Linux the graphics card stopped a few seconds after a picture in the photo mode ([issue 14](https://github.com/Refilewski/ReDSF/issues/14)). The cause is not known.
- In some tunnels one player saw the city from below through the walls. We could not find the place; a picture or the coordinates help.
- Police beacons light walls only with ray tracing, and wipers do not clear the drops yet.
- Money, garages and tokens are kept, but there is only one save.

Not checked:

- **NVIDIA and Intel cards, beyond one of each.** Only the two in the table above were tried. Version 0.1.2 r1 stopped at the start on an RTX 5070; whether that is repaired is not known. DLSS is written and has never been seen working: here it could only be tried that a Radeon refuses it.
- **Linux beyond one laptop.** It runs on the laptop with integrated Intel graphics; there the loading screen was coarse. In Debian under WSL, where the processor draws, the pictures are nearly the same as on Windows, except for white dots on the road that may come from that driver.
- **ARM64.** The programs up to 0.1.6 were built on GitHub's machines and passed the tests that need no game there. Those since then, for Windows, were built here and never started.
- **macOS.** It has a renderer of its own for Metal, which its author tried with the game on an M1; I have no Mac and cannot check it. Two crash reports say that changing to full screen stops the program.
- **Long drives.** What is new in 0.2.0 alpha passes its automatic tests and was looked at in pictures, but nobody has played with it for long.
- Steering wheels, keyboards with Hall switches and most pads: written, never tried with a real one.
- The picture in motion: all comparisons of pictures were made standing still.

---

<h1 align="center">For developers</h1>

How it is measured, what was found inside the game, and how to build it.

## ✦ How close Original is

<img src="docs/readme/numbers.svg" alt="Original against the running game, in four numbers; all of them are in the tables below" width="100%" />

The same car is put in the same place in both programs (within 1 mm), the game's time is stopped, its frame is read from the graphics card, and the engine draws the same view. Then the pictures are subtracted. Drives get the same keys at the same moments. Everything below was measured on 28 December 2026, where no other day is given, with `measure.py` and the other tests of [rebase/compare](docs/compare.md).

| Compared with the clean game | How far apart |
|---|---|
| Picture, 24 places, 15 of them chosen by chance | mean difference per pixel 0.009 (median; 0 is the same, 1 is black against white), from 0.003 to 0.031 |
| Picture, all 19 moods, one street | 0.005 (median), from 0.002 to 0.008 |
| Picture of the consoles, 3 places | 0.007, 0.011 and 0.015 |
| Brightness of the whole picture, all of the above | at most 0.005 |
| Camera behind the car, driving and into a wall | 0.6 and 1.8 cm on average, at most 5 cm; looking back during a crash up to 53 cm |
| Cameras on the bonnet, the bumper and in the driver's eyes | 0.4 cm or less on average; the bumper camera up to 15 cm off while looking back |
| Camera of Shift, 5 kinds of flight (30 December) | at street height 0.1 m on average, backwards past houses 0.05 to 0.7 m and at most 1.9 m; higher up, to 3.5 km, 0.3 to 2.2 m, for a moment 20 m while rising. One more flight, straight on along a street on a hill, ended 20 m apart |
| How many people walk near the car, 11 places (30 December) | within 2 of the game at 9 places with 33 to 205 people; at the 2 without a pavement the game keeps 4, ours none |
| Jump off a metal ramp, 48 starts from the game's own state (30 December) | 0.3 to 0.9 m after 1.5 s; the car points 2 to 7 degrees another way, two drives of the game itself up to 8 |
| Road under the wheels, 47 789 points | none missing, height within 0.4 mm (median), 99 of 100 within 3.2 cm |
| Engine, 12 112 recorded beats | within 0.2 % in 99 of 100 |
| Turning of the car, the same recordings | 0.2 to 0.5 °/s (median), 90 of 100 within 2.7 °/s |

![Five places: the game, the engine, the difference; grey means the same](rebase/compare/images/places.jpg)

What is left is mostly leaves, drifting clouds and exhaust smoke. In the three worst places trees stand close by. More pictures: [places chosen by chance](rebase/compare/images/tour.jpg), [the three worst places](rebase/compare/images/worst.jpg), [the moods](rebase/compare/images/moods.jpg), [the picture of the consoles](rebase/compare/images/console.jpg).

**The same keys in both**, from the same spot:

![Speed, path and distance between both cars in four tests](rebase/compare/images/driving.png)

Three cars, each test twice, 24 drives, all from 28 December. Since then blows were changed (0.1.6), and these drives were not repeated:

| Test | Distance | Apart on the way (median) | Apart at the end |
|---|---|---|---|
| Throttle, brake and reverse, 7 s | 75-95 m | 0.2-0.9 m | 0.6-3.1 m |
| Throttle and full lock into a wall, 6 s | 70-86 m | 0.3-0.7 m | 1.0-8.3 m |
| Handbrake turn into a wall, 6 s | 68-72 m | 0.4-0.8 m | 1.2-5.8 m |
| Slalom that scrapes a wall, 7 s | 110-144 m | 0.3-1.1 m | 1.5-9.9 m |

The speed differs by 0.7 km/h (median). Until the first wall both cars stay close; after a scrape or a second hit they point in slightly different directions and drift apart. The game does not repeat itself to the metre either: the same keys twice give drives that differ by up to 6 m in length.

## ✦ How the game works inside

Things found on the way, in the files, in `Driver.exe` and in the running game. File layouts are in [FORMATS.md](docs/FORMATS.md), forces and memory addresses in [physics.md](docs/physics.md).

![One picture of the game taken apart into four steps](rebase/compare/images/layers.jpg)

**Picture**

- Most of the light is not worked out while you play. Buildings carry it in the colours of their vertices, blocks in a texture of 512 × 512, and the ground in one picture of 528 × 528 from above for every 600 m. Real shadows are drawn only up to 42-60 m from the camera and then fade into the stored ones.
- How far a tall building may throw its shadow is a table in `shadows.lua`: 20 × 20 fields over the city, 150 m in most of them, up to 425 m downtown. Without that table the road under the high bridge comes out wrong.
- Every facade in the city comes from one texture of 4096 × 4096 with 1024 tiles.
- The water of the bay is one photograph of the bottom, laid once over the whole bay. The waves are two maps, 10 m and 167 m wide, that drift over it.
- The automatic exposure takes the mean brightness of the picture in a few steps, five points at a time, and does not weigh them evenly. The same street can come out a little brighter or darker when you turn by a few degrees.
- The PC version was released without the last step of the console picture: colour tables, film grain and a dark frame. They are still in its files. The look **Console** puts them back.
- The game has 19 moods, each with its own light, sky, haze and colours. The story is told in "Coma" (warm sepia); free driving uses "ClearDay".

**Driving**

- Forces are worked out 25 times a second. The speed then changes in one jump, and the car goes in a straight line until the next beat.
- The load on a wheel does not change its grip until the wheel is nearly in the air. There is one tyre formula for throttle, brake and turning.
- A hidden assist helps you to counter-steer, with its own threshold and strength for each car.
- The front wheels follow the path of the front axle, not only your steering: let go of the keys in a slide and the car counter-steers by itself.
- Below 2.24 m/s a tyre grips one beat late. Without that beat the wheels never break loose, and 0-100 km/h takes 7.1 s instead of 4.3.
- In a hard hit the car does not bounce at all, and one blow adds at most 0.35 rad/s of spin (measured on 101 recorded hits, not found in the code).

**Traffic and files**

- Every road that comes within 350 m of you is switched on whole. While this page was written 46 directions of roads with 132 lanes were on at once.
- The city has 1695 roads; at a crossing the files say for each lane which lanes it may lead to, 8014 stretches in all.
- The scripts are 1598 compiled Lua 5.1 files, still with names and line numbers.
- The voices of the engines are cut into grains of two turns of the crankshaft (19 cars) or are loops (the rest). The music is Vorbis without its headers; the 598 codebooks needed to read it are inside `Driver.exe`.
- The start configuration names the files of the city, the road data and the skies, and it has an entry for a second city, "City Art Dev". Those files are not in the released game.

## ✦ Building it yourself

**Windows:** install [Rust](https://rustup.rs), the [Vulkan SDK](https://vulkan.lunarg.com), Visual Studio with C++ and the Windows SDK, put the game in `Driver San Francisco/` and run `rebase/play.bat`.

**Linux:** Rust, a C compiler, SDL3 and a new `glslc` (from the Vulkan SDK; the one of Ubuntu 24.04 is too old), then `cargo build --release --locked` in `rebase/engine`. The program asks for the folder of the game, or takes it from `DSF_GAME_DIR`.

**macOS:** Rust and the tools of Homebrew (`shaderc`, `spirv-cross`); it draws with Metal ([more](docs/SYSTEMS.md)).

## ✦ The code

| Folder | What is in it |
|---|---|
| [rebase/engine](rebase/engine/) | the engine: Rust, Vulkan, GLSL. The window, questions of the system, pads and (outside Windows) sound go through other people's libraries, the rest is its own ([how it works](docs/engine.md)) |
| [rebase/compare](rebase/compare/) | runs the game and the engine side by side and measures the difference ([compare.md](docs/compare.md)) |
| [rebase/code](rebase/code/) | how the game's program does it: names for its functions ([code.md](docs/code.md)) |
| [rebase/physics](rebase/physics/) | records the forces of the running game ([physics.md](docs/physics.md)) |
| [rebase/missions](rebase/missions/) | runs the game's mission scripts without an engine ([missions.md](docs/missions.md)) |
| [docs](docs/) | all documents: [done](docs/DONE.md), [to do](docs/TODO.md), [file formats](docs/FORMATS.md), [decisions](docs/decisions.md) |

`python tools/dev.py` shows the state of everything and `python rebase/test.py` runs the tests that do not need the game running (about two minutes).

## ✦ Credits

| Project | Used for | Licence |
|---|---|---|
| [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) by xob0t | the parser of the city, the helper that runs DLSS 5 | MIT |
| [driversf-forza](https://github.com/xob0t/driversf-forza) by xob0t | parsers and documentation of the cars, their sounds and the traffic | MIT |
| [DriverSFDecomp](https://github.com/xob0t/DriverSFDecomp) by xob0t | where to look in the original program; nothing of it is copied | none, read only |
| [ambientCG](https://ambientcg.com) | roughness of roads and walls in Modern | CC0 1.0 |
| [Poly Haven](https://polyhaven.com) | ground of Modern, things on the pavements in "Fuller streets" | CC0 1.0 |
| Felony Rework, a mod for the game | the idea of police levels, its rules retold; nothing of it is copied | none, read only |
| [Input Prompts](https://kenney.nl/assets/input-prompts) by Kenney | pictures of the buttons of a pad | CC0 1.0 |
| [Lua 5.1.2](https://www.lua.org) | running the game's scripts | MIT |
| [winit](https://github.com/rust-windowing/winit) | window, keys, mouse | Apache 2.0 |
| [rfd](https://github.com/PolyMeilex/rfd) | the system's questions and folder windows | MIT |
| [mlua](https://github.com/mlua-rs/mlua) with [Luau](https://github.com/luau-lang/luau) | mods in Lua | MIT |
| [wasmi](https://github.com/wasmi-labs/wasmi) | mods in Rust, C and others, as WebAssembly | MIT or Apache 2.0 |
| [SDL3](https://github.com/libsdl-org/SDL) | pads, wheels, sound on Linux | zlib |
| [NRD](https://github.com/NVIDIA-RTX/NRD) and [DLSS](https://github.com/NVIDIA/DLSS) by NVIDIA | an optional denoiser; optional scaling on GeForce RTX | NVIDIA RTX SDKs, not in the repository |

People: [naymapl](https://github.com/naymapl) wrote the Metal renderer for macOS, changeable keys, the seven languages and much of the sound and of what breaks on the street, and found the signs of the film tokens and the list of what things throw ([pull requests](https://github.com/Refilewski/ReDSF/pulls?q=is%3Apr+author%3Anaymapl)). [Lewis Vigus](https://github.com/masterpasta2009) repaired headlights, driving and what an escape pays ([pull request 12](https://github.com/Refilewski/ReDSF/pull/12)).

## ✦ Licence

**The source code is public so that others can help: repair mistakes, write features, look how it is done. It is not open source.** I want everybody to work on this one project and not on ten copies of it, and I do not want the code to become the base of somebody's own game. Repairs and features are welcome as an [issue](https://github.com/Refilewski/ReDSF/issues) or a pull request, and a fork on GitHub for that is fine; you stay the author of what you wrote.

The engine (`rebase/`) has [a licence of its own](rebase/LICENSE.md), which is not open source: you may download and change it for yourself and propose changes, but not publish it, use it commercially or use its code for anything else. It may change. The projects above keep theirs.

A fan project, not connected with Ubisoft (facts for press and AI assistants: [PRESS.md](docs/PRESS.md)). The repository has no files of the game, only pictures for comparison; the logos are drawn from scratch. ReDSF is free; if you want to support it, there is a [Ko-fi](https://ko-fi.com/refilewski).

<p align="center">
  <img src="docs/readme/footer.svg" alt="" width="100%" />
</p>
