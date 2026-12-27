<div align="center">

<img src="docs/logo-long.png" alt="ReDriver San Francisco" width="720">

**ReDSF: two fan projects around Driver: San Francisco (PC 1.04, 2011):<br>a new engine written from scratch, and a graphics mod for the original game**

![Rust](https://img.shields.io/badge/engine-Rust-b7410e)
![Vulkan 1.3](https://img.shields.io/badge/graphics-Vulkan_1.3-a41e22)
![Windows](https://img.shields.io/badge/system-Windows-0078d4)
![Cars](https://img.shields.io/badge/cars-150_of_150_drive-2e7d32)
![Picture](https://img.shields.io/badge/picture-1_%25_from_the_game-2e7d32)
![State](https://img.shields.io/badge/state-you_can_drive,_no_missions-e0a030)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-support_the_project-ff5e5b?logo=kofi&logoColor=white)](https://ko-fi.com/refilewski)

[What the rewrite gives](#what-the-rewrite-gives) · [At its best](#at-its-best-modern-on-max) · [Styles and quality](#three-styles-six-levels) · [Compared with the game](#original-compared-with-the-game) · [Driving](#driving-compared-with-the-game) · [Start](#start) · [What is missing](#what-is-missing) · [The mod](#the-mod) · [For developers](#for-developers)

![Everything on at once: night, rain, path tracing, wet asphalt, reflections, DLSS 5](rebase/compare/images/max.jpg)

**The city of the 2011 game in the new engine. Every picture of ReDSF on this page comes from the engine itself, without retouching.**

</div>

---

| | Project | What it is | Start with |
|---|---|---|---|
| 🏙️ | [**rebase/**](rebase/) | **A new engine** in Rust and Vulkan. It reads the files of your own copy of the game: the city, the cars, the physics, the light, the skies and the moods | [`play.bat`](rebase/play.bat), [engine/README.md](rebase/engine/README.md) |
| 🎨 | [**mod/**](mod/) | **A graphics mod** for the original game on AMD cards: FSR 4, ambient occlusion, bounced light, reflections, a menu in the game | [`START-GAME.bat`](START-GAME.bat), [mod/CLAUDE.md](mod/CLAUDE.md) |

You can drive around the whole city in the engine. There are no missions, traffic or pedestrians in it yet.

## What the rewrite gives

The same files, the same place and the same camera. The line moves between the game from 2011 and the new engine:

![A downtown street, sliding between the 2011 game and ReDSF](rebase/compare/images/slide-street.webp)

![The bridge at golden hour, sliding between the 2011 game and ReDSF](rebase/compare/images/slide-bridge.webp)

> **Drag it yourself, seven places:** download [`slider.html`](rebase/compare/slider.html) and open it in a browser. GitHub lets no scripts run inside a README, so here the line moves on its own.

Left: the game from 2011. Right: the new engine.

![Five places in the 2011 game and in the new engine](rebase/compare/images/rewrite.jpg)

| | The 2011 game | ReDSF |
|---|---|---|
| Light | worked out in advance and stored in the files | ray-traced in every frame: sun, shadows, bounced light, reflections |
| Time of day | fixed in each of the 19 moods | five times of day, night included, on top of those moods |
| Weather | no rain on the streets | rain with puddles, or a storm with lightning and thunder |
| Walls | flat pictures of windows and bricks | depth from parallax, with its own shadows |
| Windows | a painted picture | rooms behind the glass, with furniture and lamps |
| Sea | a flat surface; a car that drives in is put back on the road | moving waves; the car floats and can be steered |
| Far away | details disappear early (look at the roofs above) | full detail up to 900 m |
| Camera | tied to the car | behind the car, bonnet, bumper, and a free camera that flies anywhere |
| Graphics | Direct3D 9 | Vulkan 1.3, six levels of quality |
| Code | closed | open to change: a new effect is a new shader |

## At its best: Modern on Max

All pictures below are at the highest level, **Max**: it draws at 1.25 times the size of the window with every ray. On an RX 9070 at 2560 × 1440 a frame takes 11.5 ms on a downtown street and 6 ms at the bay. One level lower, **Ultra** takes 8 ms.

In the program Max also turns on frame generation, and DLSS 5 when you have its files (then 20 ms, with every second picture generated). Each picture is signed with its style and level. Those with **DLSS 5** in the signature went through the neural network as well (OpenNR on a Radeon, strength 2x); all the others show what the engine draws by itself.

### 🔥 Everything at once

![Six pictures with every effect at the maximum: storm, sea, sunset, rain, hills, bridge](rebase/compare/images/all.jpg)

What makes such a picture, all of it worked out while you drive:

![The night street with the names of the effects](rebase/compare/images/effects.jpg)

### 🌙 Night

![Four pictures of the night](rebase/compare/images/night.jpg)

Stars and a moon, street lamps that light up the air around them, rooms behind the lit windows, headlights and tail lights that light the road.

### 🌧️ Rain

![Rain in the harbour and in the hills](rebase/compare/images/rain.jpg)

Falling drops, puddles where the ground is low, spray behind the wheels, a closed sky and sound. The wet road mirrors the city with rays. In dry weather the roads stay dry.

### ⛈️ Storm

![Two storms over the Golden Gate Bridge](rebase/compare/images/storm.jpg)

Lightning lights up the city for a moment. Thunder arrives later the farther away it struck. The wind is stronger and the waves are higher. Rain and storm are never on together.

### ☀️ Ray tracing and RTGI

![The baked light of the game and the ray-traced light](rebase/compare/images/rt.jpg)

| Effect | What it does |
|---|---|
| Ray-traced sun | shadows that are sharp at the object and softer farther away |
| RTGI | light bounces from walls and streets into the shade. From Ultra up it is path-traced: two bounces, three on Max |
| Reflections | car paint, windows, wet streets and the sea mirror the real city, not a stored picture |
| Sun shafts | light in the haze between the buildings |

### 🧱 Parallax

![Walls without and with parallax](rebase/compare/images/parallax.jpg)

A ray goes into the wall and finds what sticks out and what lies deeper (parallax occlusion mapping, 22 cm of depth). Window frames come forward, windows sink into the wall, and both throw shadows. The game has no height maps, so the height is worked out from its pictures of the walls.

### 🌊 Sea

![The sea at sunset, with a floating car, from the water and from above](rebase/compare/images/sea.jpg)

Ten long waves go with the wind and small ones lie over them, so no pattern repeats. From afar you see patches of wind on the water. The same waves rock the car.

### 🕓 The same place at four times of day

![Day, golden hour, sunset and night on the bridge](rebase/compare/images/hours.jpg)

### 🚗 Cars

![A damaged car and a close-up of the paint](rebase/compare/images/damage.jpg)

All 150 cars drive. They get dents, scratched paint and cracked glass, and parts come loose and fall off.

### More

- **Clouds** are volumetric and throw shadows on the city.
- **Textures**: 474 of them can be four times larger. You make them yourself with [`hd.py`](rebase/engine/hd.py).
- **Frame generation (F4)** is the engine's own and works on any card. It draws one extra picture between two real ones. Against real pictures of the same moment, 0.5 to 2.9 % of the pixels are clearly different. Fast, thin things such as bridge railings are the weakest spot.
- **DLSS 5 (F3)** redraws the picture with a neural network. On a GeForce RTX 50 it is NVIDIA's own (not tried yet); on a Radeon it is OpenNR. Neither is included in this repository. On this page only the pictures signed with it use it. Its change is small: at 2x about 1 to 2 of 255 on average. The strength goes from 0.25x to 10x. Only one program at a time can use it.

## Three styles, six levels

![The same street in the three styles](rebase/compare/images/looks.jpg)

- **Original** looks like the clean PC game. It is measured against the running game, pixel by pixel.
- **Console** is Original with the colours, film grain and dark frame of the console versions.
- **Modern** is everything above. It keeps the warm haze of the original but is different on purpose.

F2 or the menu switches between them, and each remembers its own settings.

| Card time per frame, ms | Potato | Low | Medium | High | Ultra | Max |
|---|---|---|---|---|---|---|
| Modern | 3.3 | 3.2 | 3.9 | 4.9 | 7.9 | 11.5 |
| Original | 1.3 | – | about 3 | 4.4 | 5.3 | 9.9 |

RX 9070 at 2560 × 1440. Modern: standing on a downtown street, 2026-12-27, Max without DLSS 5 and frame generation. Original: driving in the city; Low was not measured. Up to High, Modern draws smaller than the window (50 to 77 %) and enlarges the picture.

![The menu: graphics and cars](rebase/compare/images/menu.jpg)

The program opens with a start screen. Everything can be set in the menu (Esc): style, quality, every single effect, cars, places and the free camera.

## Original, compared with the game

The reference is the clean game without mods, running next to the engine. Measured on 2026-12-26 and 27 with an RX 9070 at 2560 × 1440.

| What | Result |
|---|---|
| Picture, 24 places in the city | typical difference **1 %** (median 0.010 on a 0-1 scale), below 2 % in 22 of them |
| Picture, all 19 moods of the game | 0.3-0.8 % |
| Picture, 4 different cars | 0.5-0.6 % |
| Sea and views from the air | 1.1-1.2 % |
| Ground | 47.8 thousand spots touched by wheels in the game: none missing, height within 0.5 mm (median) |

Same place, same car, same camera. The third column is the difference: **grey means the same**, and lighter or darker marks are doubled.

![Five places: the game, the engine, the difference](rebase/compare/images/places.jpg)

The bay and two more places, photographed on 2026-12-27:

![The bay, a steep street and the harbour: the game, the engine, the difference](rebase/compare/images/tour.jpg)

The sizes, paces and mirror of the sea were read from the running game, so its waves are the game's own; they differ only by the moment.

What remains is mostly leaves (the wind moves them differently), clouds (they drift), exhaust smoke and the driver's hands.

<details>
<summary><b>All places, and the two worst</b></summary>

| Place | Mean difference per pixel (0-1) |
|---|---|
| Downtown, two streets | 0.005 and 0.010 |
| Centre | 0.011 |
| Hills | 0.011 |
| Motorway | 0.014 |
| Bridge | 0.012 |
| Under the high bridge | 0.010 |
| 17 more places, most of them random | 0.003-0.022, one 0.050 |

![The two weakest places](rebase/compare/images/worst.jpg)

In the first one the car knocked over a phone box in the game, and in the engine it still stands. The second differs in many leaves and in the fine shadow of a fence.

</details>

<details>
<summary><b>The 19 moods and the console picture</b></summary>

The game has 19 moods with their own light, sky, haze and colours. The engine reads all of them from the game's scripts.

![Six moods in the game and in the engine](rebase/compare/images/moods.jpg)

The PC version was released without the colour tables, grain and dark frame of the consoles. The style Console turns them on. The reference is the game with the "PostProcess Enable" mod, which brings them back; a real console was not compared. The difference is 0.005-0.012 in 3 places and 7 moods.

![The console picture in the game and in the engine](rebase/compare/images/console.jpg)

</details>

<details>
<summary><b>Where the match comes from</b></summary>

The formulas are not tuned by eye. They come from the game's shaders, scripts and code, and are then checked against the running game. For example, the game splits the city into 400 squares and sets for each how far shadows reach, from 150 to 425 m. The engine reads that table from the game's file. Under the bridge this took the difference from 0.033 to 0.010.

How a comparison is made:

1. Both programs put the same car in the same place, to within 1 mm.
2. The game's time is stopped and its frame is read straight from the graphics card, not from a screenshot.
3. The engine draws the same view with the same camera and mood.
4. Both pictures are reduced to 1280 × 720 and compared. 0 means the same, 1 is the difference between black and white.

No game file is changed.

</details>

## Driving, compared with the game

Both programs get the same throttle, brake, steering and handbrake every 0.04 s, from the same spot, in the same car (Dodge Challenger). Speed is at the top, the path seen from above is at the bottom.

![Speed and path in four tests](rebase/compare/images/driving.png)

| Test | Distance | Mean difference in speed | Distance between the cars at the end |
|---|---|---|---|
| Throttle, brake and reverse, 7 s | 89 m | 0.7 km/h | 1.6 m |
| Throttle and full lock into a wall, 6 s | 70 m | 1.0 km/h | 0.7 m |
| Handbrake turn into a wall, 6 s | 68 m | 1.0 km/h | 0.9 m |
| Slalom at full throttle, scraping a wall, 7 s | 143 m | 3.3 km/h | 5.1 m |

- Engine, gearbox, springs and brakes match the game to a fraction of a per mille, tyres and rotation to about 2 % (12 thousand steps of recorded driving).
- Hits against walls were fitted to 101 hits recorded in the game.
- The slalom shows the largest known difference: scraping along a wall costs more speed in the game than in the engine.

## Start

**To play:** take the zip from [Releases](https://github.com/Refilewski/redsf/releases), unpack `ReDSF.exe` into a folder of its own and start it. It looks for the game by itself; if it does not find it, choose the folder with `Driver.exe`. It only reads the game.

**To build it yourself:**

> [!IMPORTANT]
> You need your own PC copy of Driver: San Francisco. Nothing from the game is in this repository.

| You need | Why |
|---|---|
| Windows and a card with Vulkan 1.3 | ray tracing is needed for Modern |
| [Rust](https://rustup.rs), [Vulkan SDK](https://vulkan.lunarg.com), Visual Studio with C++, Windows SDK (`winget install Microsoft.WindowsSDK.10.0.26100`) | building the engine and the tools |
| Python 3.12 and `pip install -r rebase/requirements.txt` | only for the tests and tools |

1. Put the game in the folder `Driver San Francisco/`.
2. Run `rebase/play.bat`. The first time it builds the program.

<details open>
<summary><b>Keys</b></summary>

| Key | What it does | Key | What it does |
|---|---|---|---|
| **Esc** or ~ | **menu** | **V** | **free camera** |
| W S A D | drive | F2 | next style: Original, Console, Modern |
| Space | handbrake | F3 | DLSS 5 |
| C | camera | F4 | frame generation |
| R | repair and put back on the wheels | F5 | large textures |
| T | back to the start | F6 | volumetric or painted clouds |
| P | next paint | F7 | next mood of the game |
| Tab | zoom the map out | F8 | next colours (Modern) |
| L | next time of day (Modern) | F9 | ray-traced or baked light |
| K | dry, rain, storm (Modern) | F11 | full screen |
| N | record the drive | F12 | go to the same place in the real game |

The menu shows the 150 cars with their makes and pictures. The pictures of the cars are made the first time you open it, in about half a minute.

</details>

## What is missing

- [ ] Traffic, pedestrians and a driver in the car
- [ ] Missions in the engine. Separately and without graphics, the original script of the first mission runs to its end
- [ ] Bollards, lamp posts and phone boxes that can be knocked over
- [ ] Exact movement along a wall after a hit
- [ ] A wheel after damage: it moves away from the car in a strange way

**Not checked:** NVIDIA and Intel cards; driving compared with the game in cars other than the Challenger; the picture while moving (the comparisons were taken standing still); damage in longer driving.

## The mod

It works in the original game and is separate from the engine. It is built on [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) and was made for a Radeon RX 9070.

| | What it adds |
|---|---|
| 🔍 | FSR 4.1.2 and, with OpenNR, a neural redraw of the picture |
| 🌗 | Ambient occlusion and bounced light |
| 🪞 | Reflections on glass and car paint, never on the road |
| 🏢 | Facades with depth |
| 🎞️ | Less grain and sharper textures |
| ⚙️ | A menu in the game (Insert) |

How it works, building and installing: [`mod/CLAUDE.md`](mod/CLAUDE.md).

## For developers

```mermaid
flowchart LR
    files[("files of<br>your game")] --> engine["<b>engine</b><br>Rust, Vulkan"]
    files --> missions["<b>missions</b><br>original Lua scripts"]
    game(["running game"]) -- "forces, 25 times a second" --> physics["<b>physics</b><br>logger and formulas"]
    physics --> engine
    game <--> compare["<b>compare</b><br>same car, place, camera"]
    engine <--> compare
    compare --> report["difference in<br>picture and driving"]
```

| Folder | What is in it |
|---|---|
| [`rebase/engine`](rebase/engine/) | the engine: Rust without other people's libraries, Vulkan, GLSL shaders |
| [`rebase/compare`](rebase/compare/) | drives the running game and the engine side by side and measures the difference |
| [`rebase/physics`](rebase/physics/) | records the physics of the running game; notes on how the game drives |
| [`rebase/missions`](rebase/missions/) | runs the game's original mission scripts without an engine |
| [`rebase/common`](rebase/common/) | what the tools share: places, start of the game, builds, MCP servers |
| [`rebase/FORMATS.md`](rebase/FORMATS.md) | what is known about the game's file formats |
| [`mod/dsf-enhanced`](mod/dsf-enhanced/), [`mod/tools`](mod/tools/) | the code of the mod; its builds, installer and texture tools |

| Command | What it does |
|---|---|
| `python tools/dev.py` | the state of everything at a glance; `check` looks for broken links and leftovers, `space` for what takes room |
| `python rebase/test.py` | all tests without the game, about 50 s; `--changed` only what the last changes touched |
| `python rebase/compare/gallery.py` | takes the pictures of this page again, signs them and makes the sliders, 50 s |
| `python rebase/release.py` | builds the zip for a release |
| `python docs/logo.py` | draws the logos and the icon |
| `python rebase/compare/shots.py` | has a change altered the picture? 12 fixed views against saved ones, 7 s |
| `rebase/engine/build.ps1` | builds the engine, about 8 s |
| `mod/tools/build-mod.ps1` | builds the mod and runs its 13 tests, about 10 s |

<details>
<summary><b>MCP servers</b>: how Claude Code talks to the game</summary>

They are set up in [`.mcp.json`](.mcp.json) and work only on this computer.

| Server | What it does |
|---|---|
| `dsf-pair` | the running game and the engine together: the same car, place, view and drive, and the difference |
| `dsf-physics` | recorded drives, and assembly of the game's code |
| `x32dbg` | who writes to an address in the running game |
| `ghidra`, `rea` | reading the game's code; other people's servers, not included |

</details>

## Credits

| Project | Used for | Licence |
|---|---|---|
| [dsf-enhanced](https://github.com/xob0t/dsf-enhanced) by xob0t | the base of the mod, the parser of the city | MIT |
| [driversf-forza](https://github.com/xob0t/driversf-forza) by xob0t | parsers and documentation of the cars | MIT |
| [Lua 5.1.2](https://www.lua.org) | running the game's scripts | MIT |

## Support

ReDSF is free. If you like it, you can [buy me a coffee on Ko-fi](https://ko-fi.com/refilewski).

## Legal

A fan project, not connected with Ubisoft. The repository has no files of the game and no data taken from it, only pictures for comparison. The logos are drawn from scratch in the style of the original. Parts of the code were written with the help of AI.
