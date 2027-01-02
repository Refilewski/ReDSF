# Systems and hardware: Linux, NVIDIA, ARM64, Android, weak and strong computers

The user's wishes of 2026-12-28: the whole project on as many systems as possible, on the worst and the best hardware; Linux and NVIDIA built in so strongly that the picture equals the one on a Radeon; one choice between DirectX 12, Vulkan or something else, "so that it is best"; minimum and recommended requirements. Added the same day: processors of the kind ARM64, old devices, and perhaps help for Android through GameNative and Winlator.
Written on 2026-12-28. Marks: *measured* here, *estimated*, *from memory* (check before relying on it).

## State (2026-12-28)

| System | State |
|---|---|
| Windows x64 | everything is tried here (RX 9070, and the card inside the Ryzen) |
| Linux x64 | runs in Debian 13 under WSL on Mesa's software driver (lavapipe): the tests, pictures of Original, Console and Modern with rays, 0 Vulkan errors, the window on Wayland (about 1.3 pictures a second, the processor draws). Since 2026-12-29 on a real card too, the Intel below, on a laptop; its loading screen was coarse (`TODO.md`, 2.1). **Not tried:** X11 (stopped here because `libxkbcommon-x11.so` is missing), sound, pads, folder window |
| Windows ARM64 | built here (`build.ps1 -Arm`) and on GitHub's ARM64 machine, where the 75 tests without the game pass; the game itself was never started there |
| Linux ARM64 | the same, on GitHub's machine |
| macOS (ARM64) | **draws with Metal** since 2026-12-28 (below); tried with the game on an M1 (8 GB, macOS 27.3): Original, night, rain, Modern without and with rays, the window, the 75 tests. Not tried: an M3 or newer, driving judged by a player, HDR (not written), pads |
| GeForce | **runs on an RTX 4080** (reported 2026-12-29: 0.1.3, Windows, driver 621.47, Modern, Custom, 2560x1440, 90 fps, 18 min). Before that: **stopped at the start** in Modern (first report, 2026-12-29: RTX 5070, driver 621.72, 3840x2120, 0.1.2-r1): the first frame, in "light rays" (`bounce.comp`), less than a second after "shadow smoothing", so not the 2 s limit of Windows. **Likely cause repaired on 2026-12-29, not proven**: the shaders with rays read the list of things to draw from addresses that were not multiples of 8, as they had promised (`Draws` in `common.glsl`, `ROOM` in `city.rs`). Radeon forgives that. The checks on the card (GPU-AV) counted 9093 such mistakes before and 0 after, by day and at night in rain, and found nothing else. Whether it was the crash, only a GeForce can tell: ask the reporter. Since then the log names the part that did not finish and what `VK_EXT_device_fault` says. DLSS is written |
| Intel | **runs on an HD Graphics 630** (KBL GT2, the user, 2026-12-29: 0.1.3, Linux, driver 26.3.3, Original, Potato, 1920x1080, 25 fps, 2 min). Its clock (36 bits), its rule for pictures beside buffers in memory and the missing 64-bit integers are taken care of |

- **One picture on two drivers:** Original at 640x360 differs by 2.4 of 255 in the mean between the RX 9070 and lavapipe, Modern at 320x180 by 4.2. Seen: white dots on the road and a few on chrome, only on lavapipe. They are in the picture of marks on the asphalt (`m.marks`) as it is read, so the driver seems to unpack this compressed picture differently (a guess, not proven). Look for them on the first real GeForce or Intel.
- **A mistake only Linux could show:** with a single kind of memory (cards inside processors, Macs, lavapipe) the engine wrote into a block that the processor cannot reach, and stopped (`Gpu::take`).
- **How to try it here:** `wsl -d Debian`, Rust from rustup in the home folder, `CARGO_TARGET_DIR` outside `/mnt/c`, `cargo build --release --locked`; shaders come from `target/spv` when Windows built them before (or a new `glslc` there; the package of Ubuntu 24.04 is too old and fails with "OpSampledImage ... different basic block", seen on GitHub on 2026-12-28). Reading the game through `/mnt/c` takes minutes: `ReDSF --pack FILE` once, then start that file. `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json` chooses lavapipe.
- **Without devices:** `.github/workflows/build.yml` builds Linux and Windows, x64 and ARM64, on GitHub's machines and runs the tests without the game. macOS was taken out on 2026-12-28 (the user: skip the Mac; its last build is run 52229958000). The shaders still need a Mac, unless they did not change: `gh workflow run build.yml -f shaders_from=RUN` takes them from an earlier good run (kept for 14 days) and stops when `src/shaders` or `build.rs` changed since. A red macOS job with "The job was not acquired by Runner" and no steps is not a mistake of ours: GitHub had no free Mac for 15 minutes (run 52229240432). Start it again: `gh run rerun RUN --failed`.
- **Trap of a release** (2026-12-29): Luau (C++) carried this computer's path into the program; `release.py` stopped it. `build.ps1 -Public` now cuts it off with `/d1trimfile`. After changing such a setting `cargo clean -p mlua-sys -p luau0-src` in `target/public`, cargo does not notice it.
- **A release:** the version in `Cargo.toml` and `Cargo.lock`, commit, push, `gh workflow run build.yml`, `gh run download RUN -n linux-x64 -D FOLDER/linux-x64` (also linux-arm64, windows-arm64), `python ../release.py --others FOLDER`, tag, `gh release create --prerelease`.
- Needed on Linux: Vulkan 1.3 driver, `libsdl3` for pads and sound (without it neither), `libxkbcommon` (X11: also `libxkbcommon-x11`), the desktop portal for the folder window, zenity for questions (they are written to the console too).

## Metal (macOS)

`src/metal.rs` has the same names as `gpu.rs`, `src/metal.m` talks to Apple's frameworks, `src/fx.rs` puts MetalFX in the places of FSR. `build.rs` translates the shaders with `spirv-cross` into `target/msl` (`glslc -DMETAL` first; in `trace.glsl` the world for rays is then a binding, not an address). Needed: `brew install rust shaderc spirv-cross sdl3`. `--features vulkan` takes `gpu.rs` instead (compiles on 2026-12-28, never run on a Mac).

Measured on an M1 on 2026-12-28, graphics card only:

| What | ms |
|---|---|
| Original High, 1920x1080, day / night / rain | 9.5 / 9.9 / 14.3 |
| Original High, 3360x1850, all of it / 67 % with traffic and people | 21.8 / 14.5 |
| Original at 50 % with MetalFX, 3360x1850 | 23.5: MetalFX itself takes about 12 ms at this size, so it pays only where the light is expensive (rays) |
| frame between by MetalFX, 1920x1080 / 3360x1850 | 16.5 / 48: too slow on an M1 |
| Modern with rays, 1280x720 from 50 % (`DSF_RAYS=1`) | 99, of it 63 for the light from around |

Measured on an M6 (12 cores, macOS 27.3.1) on 2026-12-29: Modern with rays, clear afternoon, 60 cars and people, the car pulling away, `--shot` with 60 frames, one run each; a whole frame in ms, and with the frame between ("gen") it is every second one that is shown:

| Modern | ms |
|---|---|
| 2560x1440 Ultra, 100 %, without / with gen | 33.7 / 40.4 |
| 2560x1440 Ultra with gen, 77 % / 67 % | 29.9 / 26.4 (67 % at night 28.5, in rain 27.3) |
| 2560x1440 without gen, 50 %, Ultra / High | 15.3 / 14.6 |
| 3840x2160 Ultra, 50 %, without / with gen | 27.3 / 39.6 |
| 3840x2160 Ultra, 50 %, with gen, no clouds / no motion blur / neither | 35.3 / 35.5 / 31.7 |
| 3840x2160 with gen, High 50 % / High 67 % / Medium 50 % | 37.7 / 48.9 / 37.4 |

The frame between costs 5.5 to 6.5 ms at 2560x1440 and 12 at 3840x2160. On a screen of 60 Hz it needs a frame below 33 ms: 2560x1440 does that, 3840x2160 only just without clouds and blur. The levels hardly differ here; the size does. Not measured: the pace in the window over a longer drive.

- **Frames in between by MetalFX, repaired 2026-12-29** (naymapl, pull request 7: torn wheels and a trail behind the car). Compared with the true frame of the same moment (2560x1440, 30 frames a second doubled, no motion blur):
  - A dark band and a second number plate on the road behind the car: MetalFX takes the camera's matrices since macOS 27 (`worldToViewMatrix`, `viewToClipMatrix`) and got none. Given now (`metal.m`). Behind the car at 112 km/h: 34.4 dB before, 37.7 with them, 38.0 with the mending below.
  - Torn wheels, also with "Motion and depth": a wheel turns by a large part of a circle between two pictures. While frames in between are made, a wheel moves as its hub does (`hubbed` in `carmodel.rs`). Price: its own turning is then not in the motion blur.
  - Smoke stuck to the wheel: smoke has no movement of its own; both pictures are mixed there, as "Motion and depth" always did (`between.comp` with `MEND`). The wheel in a bend: 20.5 dB before, 22.8 after.
  - The car's shadow (naymapl's pictures and two films, 2026-12-29): it goes with the car, the road under it does not, and MetalFX tears its edge in every second picture. `MEND` finds the stone that is at a pixel halfway (in the city, not on the screen: half of the way on the screen is some pixels off). In the car's shadow and close to the car (`ofCar`, the boxes of the car seen from the sun, see below) both pictures are mixed at the same place beside the car, elsewhere at the same stone. Within 25 m the still city takes the stone and not MetalFX's guess; where the two disagree above the road (reflections in windows) MetalFX stays.
  - **What did not work, do not try again: a yes or no for every pixel.** Rays to the sun and a comparison of brightness chose between the two ways; on a straight road that was fine, but in the spotted shadow of trees and in a slide it tore the road into scraps (naymapl's film: "still a massacre"). Also dropped: moving with the car only where the light of the two pictures differs (the scraps come back), five rays instead of nine (thin lines beside the shadow).
  - Measured (2560x1440, 77 %, High): the picture in between against the real one after it, with blur, at 103 km/h, pixels more than 30 off: left of the car 1.16 % at first, 0.60 with rays, 0.41 now; below it 5.98, 0.88, 0.52. The frame in between 6.6 ms (8.1 with rays), a frame 28.1 (29.7).
  - Price: against the true frame without blur the road close to the car is softer than with rays: 28.6 to 27.7 dB at 103 km/h, 26.0 to 25.4 at 125, 33.5 to 31.0 in the sun at 80 km/h. Left: people beside the car in a tight bend.
  - Test it with blur, above 100 km/h **and** in a slide under trees: `--place 19 --gas 1 --steps 1400` (also 1500, 1700, 1850) `--slide --every 8 --frames 12 --between m.png`. The films: 6 % of the pictures stayed on the screen for a wrong time, before and after.
  - A car that is seen in both pictures is moved by its own way and not by MetalFX, which also takes the grey shapes off the tyres. The wheel in a bend: 23.5 dB.
  - **Leaves, white lines and other cars** (the same day, after that). A leaf bears the mark of a car in the picture of numbers (`0x8000`), so its place was filled from one picture only: black where the car's shadow had just come. Its number is 63 (`LITTER`), `goes` in `between.comp` leaves it out. A white line was seen twice because the box that stands for the shadow was too large: now bumpers, bonnet with boot, and cabin, with half of the car's way as margin and 0.25 m to fade. Wider upper boxes were tried: the line is double again.
  - `CarPainter::near` gives the shader the player's car and up to eight more within 30 m of the camera as boxes with their way since the last picture (`boxed`). Their shadows go with them, and a car that crosses the screen fast is looked for in the new picture, then in the last one (`goneOn`), which also takes away the cut at the edge of the screen.
  - Measured against the true frame, before and after: a red car close by in a slide 1.99 to 0.97 % of the pixels more than 30 off (29.7 to 31.3 dB); the whole picture 3.68 to 3.36 % at 103 km/h, 7.52 to 7.02 at 125; the sun at 80 km/h 1.62 to 1.05. The flicker left of the car went up a little, 0.41 to 0.54 %. The time is the same: 28.4 ms, 6.7 of it the frame in between.
  - The scale of the movement and the jitter were right: other values were worse or the same.
  - `MEND` and the wheels also count for FSR on Windows: tried on Windows on 2026-12-30 (RX 9070, FSR, 2560x1440, High, no blur; picture in between against the true one, pixels more than 30 off, before and after): straight on at 117 km/h 3.97 to 1.92 %, in a slide 5.72 to 4.23 % (close to the car a little worse, 9.3 to 10.7), in a bend 0.50 to 0.22 %, in rain 5.11 to 5.60 %, a little worse. Left: thin steps along the edge of the roof in a fast bend.
- **Lists of fixed numbers in shaders:** spirv-cross copies them for every pixel; the light took 51 ms at 1920x1080. `once` in `build.rs` reads them from one place, and `light.comp.day` leaves out night and weather: 1.4 ms.
- **Tiny stutters while driving** (2026-12-29, Mac mini M6, 2560x1440, High, scale 77 %, frames in between, screen of 60 Hz, a window beside the screen, 28 s in three places): 36 pictures stood twice as long, in groups every two seconds; after spreading the clouds over the sky (`PICTURE.md`, "Clouds") none. In the later runs of 19 to 20 s 0 to 3; one had 14 and a pause of 1.3 s, not explained and not seen again. The jump to another place still takes 10 to 20 beats.
  - **0.1.5 before and after these repairs** (2026-12-29, the same Mac and settings, both built the same evening, the same drive; two runs each where two numbers stand):

    | | 0.1.5 | with the repairs |
    |---|---|---|
    | pictures that stood twice as long, in 28 s of driving | 18, 14 | 1, 0 |
    | steps of the game within 2 ms of the beat of 33.3 | 83, 86 % | 96, 97 % |
    | a frame on average / the longest, place 1 (`--frames 60`) | 27.7 / 38.6 ms | 26.2 / 28.6 ms |
    | the same, place 19 | 25.8 / 37.7 ms | 24.2 / 25.8 ms |
    | clouds, place 1 (with and without them) | 3.8 ms | 1.4 ms |
    | the picture in between | 5.7 ms | 6.7 ms |
    | picture in between against the true one, more than 30 off: car's shadow in the sun, 80 km/h | 4.5 % (23.8 dB) | 1.5 % (31.2 dB) |
    | the same, whole picture | 2.5 % (27.9 dB) | 1.1 % (32.3 dB) |
    | the same, wheel in a bend | 20.7 % (20.4 dB) | 9.4 % (23.5 dB) |
    | the same, whole picture in a bend | 5.2 % (26.1 dB) | 5.6 % (25.9 dB), a little worse |
    | the same, whole picture at 112 km/h | 0.75 % (32.1 dB) | 0.75 % (34.0 dB) |

  - `pace.rs`: where the screen waits for its beat, the game moves by whole beats and not by the time measured by the processor. Steps within 2 ms of 33.3: 88 to 96 %. macOS only.
    - **In a drift** (naymapl, 2026-12-30: "above all when going into a bend fast"): the screen was even, the game was not. The loop has a round of 49 ms and soon after one of 22 (22 of each in 40 s, up to 26 in 16 s of drifting); the queue before the screen takes that up, but the pace paid it back within a few pictures with steps up to 3.1 ms too long, seen where the camera turns by 2.7° a picture. Now 2 % of it a picture (`BACK`). The same rounds of a drift: steps more than 1 ms off 8.5 to 0 %, the largest 3.1 to 0.3 ms. Measured in a window beside the screen, 2560x1440, High, 77 %, frames in between; naymapl then drove it on the full screen: "definitely better".
    - Looked at and not the reason: the card's time in a drift (25.3 ms as straight ahead, without a window), the camera (turns evenly), the frame in between (stands where the true one does), the rule for smoke in `between.comp` (3.2 to 3.0 % of the pixels), the forces 25 times a second as in the game (about a pixel).
    - A trap: the time of a part in a window contains the wait for the screen ("glass and smoke" 10 ms instead of 0.3), so parts are compared without a window. A program outside of the .app reads its settings beside itself, not from Application Support.
  - The card is still at its limit there: 33 ms on average of the 33.3 there are. What each thing costs of 29.4 ms at place 1: scale 77 to 67 % 3.4, to 59 % 5.6, motion blur 1.9, sun shafts 0.8, relief 0.8, flare, sharpening and frame together 0.3, the picture in between 6.7.
  - A trap: a self-driving `Pilot` in the loop takes 60 ms every sixth frame, which looked like a stutter of the game.
- **Pictures that no shader writes into** (`Image::drawn`) are packed by the card, all others are not: 5 to 10 % of a frame.
- Driving with 60 cars and 60 people at 2048x1280 and 67 %: about 11 ms, 2 of 840 frames took longer than 16.7 ms.
- Rays are on by themselves only where the card has parts for them (M3 and newer); `DSF_RAYS=1` turns them on for an older one. Without rays Modern has the light of Original.
- Without `config/graphics.txt` a Mac without such parts starts with Original at 67 %.
- **ReDSF.app:** `./app.sh` builds it and puts it into /Applications, with SDL3 inside, signed only for this Mac; its own files are in `~/Library/Application Support/ReDSF` (`data::own`), not beside the program. `icon.swift` makes the icon from `docs/icon.png`. Not to be passed on (`../rebase/LICENSE.md`).
- **Fullscreen in another resolution** (repaired 2026-12-29): on an M6 with an LG 5K the program ended with "failed to set video mode" (winit). macOS lists some modes twice, with the same size and pace, and refuses one of the two (error 1001); the last one was taken, which was the refused one for 2560x1440, 1920x1080, 1600x900, 1280x720 and 1024x768. `modes` in `win.rs` leaves out what `CGDisplayModeIsUsableForDesktopGUI` says no to. Tried from `config/window.txt` at 2560x1440 and 1920x1080: the screen switches and comes back. If a screen refuses a mode that macOS calls good, winit still ends the program.
- To do: an M6 in the window over a longer drive; MetalFX's denoiser; HDR.

## Libraries of others

| | For what | Licence | Where |
|---|---|---|---|
| winit 0.30 | window, keys, mouse on every system | Apache-2.0 | built in (`win.rs`) |
| rfd 0.18 | questions and choosing a folder with the system's own windows | MIT | built in (`system.rs`) |
| SDL3 | pads, wheels, Hall keyboards; sound outside Windows | zlib | `third_party/SDL3`, or the system's own |
| Input Prompts 1.5A by Kenney | pictures of the buttons of a pad | CC0 | `assets/pads.png`, built in (`CONTROLS.md`) |
| NRD 4.18 | a denoiser to choose, off by default because ours is better (`PICTURE.md`) | NVIDIA RTX SDKs | `nr/NRD.dll`, never in the repository |
| DLSS 310.9 | smooth edges and a larger picture on GeForce RTX | NVIDIA RTX SDKs | `nr/sdk/nvsdk_ngx_s.lib` is linked in when it is there (`build.rs`, `cfg(ngx)`); the network, `nvngx_dlss.dll` (59 MB), beside the program or in `nr/`; the one for the package lies in `nr/sdk/`, where neither the engine nor OpenNR looks |

- **NVIDIA's licence was accepted by the user on 2026-12-28**, for both. It wants: no file of theirs in an open repository, their names on the loading screen and in About (`lent` in `menu.rs`), the licence text with the program, their written word before advertising with them, and a notice before anything is sold. `third_party/` is **not** ignored by git, `nr/` is.
- **DLSS** (`dlss.rs`): in the menu only when a GeForce, the file and the driver say yes; Auto does not choose it, because nobody has seen it. On the RX 9070 it was only seen refusing (0xBAD00001, "not supported"), and TAA took over. `DSF_DLSS=1` asks on any card. Its structures were measured with the C++ compiler. To check on a GeForce: the direction of movement and jitter, the log lines `NGX:`.
- **What may go into a release** (licences read on 2026-12-28, not by a lawyer): `nvngx_dlss.dll` yes, as a part of the program and under the conditions above (point 1c of NVIDIA's licence); `release.py` packs it for Windows x64 since 0.1.2-alpha.2 (the user's word). DLSS 5 no: OpenNR's weights are made from NVIDIA's models, and `nvngx_dlssnr.dll` comes from RTX Remix, not from the DLSS SDK. The OpenNR libraries are also unsigned and unchecked, and `nr/` takes 1.5 GB.
- **Open:** the switch "DLSS 5" (`menu.rs`) is in the menu of Modern also when `nr/` is missing, as in the released program: nothing happens and only the title of the window says why.
- **NRD** built here: `cmake` with `NRD_EMBEDS_SPIRV_SHADERS=ON`, without DXBC and DXIL, static runtime, `SHADERMAKE_FIND_DXC=OFF` with the `dxc` of the Vulkan SDK (else it downloads 74 MB by itself), `CMAKE_SHARED_LINKER_FLAGS_RELEASE="/INCREMENTAL:NO /PDBALTPATH:NRD.pdb"` (else the path of this computer stays in it).
- Looked at and left out: `ash` (our `vk.rs` is made from the headers), `serde_json`, `png` and sound decoders (ours are small and work), a physics engine (ours follows the game). Open Image Denoise would fit the photo mode only.

## The choice: Vulkan stays

| | Vulkan | DirectX 12 |
|---|---|---|
| Windows 10 and 11 | yes | yes |
| Linux, Steam Deck | yes, by itself | only translated into Vulkan (vkd3d-proton) |
| Radeon, GeForce, Intel | all three | all three |
| what we have | the whole engine, all shaders, the checks | four small bridges for libraries of AMD and NVIDIA |
| FSR 4 and AMD's frame generation | yes since the SDK 2.4 (`GRAPHICS.md`, "AMD") | yes |
| AMD's Ray Regeneration | no | yes |

- DirectX 12 would mean writing the picture again and would lose Linux; two of them at once would double every shader and every test. The others fall out earlier: OpenGL has no ray tracing, Metal is only for the Mac, where the game does not exist.
- **The rule that makes the picture the same everywhere:** everything that decides how it looks is made by our own shaders in Vulkan. What belongs to a maker (FSR 4, DLSS, DLSS 5, Anti-Lag, Reflex, denoisers) comes only at the end of a frame, can be left out, and has a counterpart of ours. So a GeForce gets the picture of the Radeon and only the last step is another one.

## What was measured (2026-12-28)

One street in driving traffic, without DLSS 5 and frame generation; time of the card for a picture:

| Card | Size | Original, Potato | Original, Low | Modern, Potato | Modern, High |
|---|---|---|---|---|---|
| the one inside a Ryzen 7 9800X3D (2 cores of RDNA 2, about the weakest with rays there is) | 1280x720 | **20.9 ms, 48 fps** | 30.5 | 56.2, 18 fps | |
| RX 9070 | 1920x1080 | 1.2 | | 3.2 | 5.6 |
| RX 9070 | 2560x1440 | 1.3 | | 3.3 | 4.9 to 6.8 |

**Later on 2026-12-28, after `cull.rs`** (`engine.md`, "What is not drawn"): the weakest card, Original Potato at 720p, needs 9 to 12 ms with 60 cars and 60 people, so 80 to 110 fps; Modern Potato 50 ms, Modern Lowest 37 ms (27 fps); Lowest is called Potato since later that day, the old Potato is gone. See "Weak computers" there.

**Original on weak cards, 2027-01-01** (the user: "trzeba jakoś bardziej original zoptymalizować"). The card inside the 9800X3D, 1280x720, Original Medium, 40 cars, one place, 25 pictures:

| | before | now |
|---|---|---|
| noon, dry | 19.6 ms, 51 fps | 14.9 ms, 67 fps |
| night, dry | 29.7 | 13.7 |
| night, rain | 41.6 | 17.8 |

What did it: below High the shadows of Original come from the two maps of the sun and not from rays, also on a card that has rays (`Screen::rays`; light 11.2 to 4.1 ms); at night and under a grey sky there are no maps (4.9 ms); the two maps of the city take turns, one in each picture (`Maps::look`, 4.9 to 2.9 ms); rain asks the light map for a roof instead of a ray (6.4 to 0.6 ms); no beams in clear air. A card without rays had 17.1, 21.5 and 23.8 before and has the same as above now. Left by day: shapes 4.8, light 4.1, shadows 2.9, picture effects 2.4. The price: no shadows of the moon below High and on cards without rays. Not measured: a GeForce or a laptop, a slow processor.

Second look the same day: edges from many frames (`edges=2`) cost 4 to 5 ms of 10 to 17 on that card, so "automatic" (FXAA below High) is the right choice for weak ones; the tiled version of `still.comp` was no faster in Original and not the same picture, so it is not used there. The processor: 20 s of driving with traffic and no picture took 1.7 s on a 9800X3D (1.4 ms for each sixtieth of a second, reading the city included). No threads are started while driving except by blows to the car.

Memory of the computer 0.7 GB in use, 2 GB asked for; of the card 1.4 GB in Original, 2.4 GB in Modern at 720p (2.5 at 1440p). The program is 10 MB, the game 11 GB. Vulkan errors 0 on both cards. The processor: 6 s of work in a run of 3.5 s with 60 cars and 60 people, loading included; a slow processor was not tried.
Try a card: `DSF_GPU="(TM) Graphics"` (a part of its name). `DSF_NO_RAYS=1`: a card without ray tracing. `DSF_NO_AMD=1`: without AMD's extensions. `DSF_SAFE=1`: without both and every other extra. `DSF_DETAIL=1`: the log names every compute shader.

## Requirements, first version

In the README of the repository too. Only the two cards above were measured.

| | Minimum: Original, Potato or Low, 1280x720 to 1920x1080 | Recommended: Modern, High, 2560x1440 |
|---|---|---|
| System | Windows 10 64-bit (*estimated*; tried only on 11) | Windows 11 |
| Processor | 4 cores (*estimated*) | 6 to 8 newer cores (*estimated*) |
| Memory | 8 GB (*from the measured 2 GB*) | 16 GB |
| Card | Vulkan 1.3, 2 GB: GeForce GTX 900, Radeon RX 400, Intel Arc or the one inside a newer processor (*estimated*, the last one measured) | ray tracing and 8 GB: Radeon RX 6700 XT, GeForce RTX 3070 or better (*estimated*); measured: RX 9070 |
| Disk | 11 GB for the game's files | the same, more with the larger textures |

To do before a release: a real GeForce, a real Intel, Windows 10, a computer with 8 GB and an old processor. Nobody here has them: a zip for testers with one command that takes the pictures of `shots.py`, the times and the log, and packs them.

## ARM64, old devices, Android

Looked up on 2026-12-28, nothing was tried on such a device; nobody here has one.

**What the code still needs for phones and boards**

| Obstacle | Where | What to do |
|---|---|---|
| BC textures are demanded | `gpu.rs`, features and the upload of a DDS | ask whether the card has them; otherwise unpack BC1 and BC3 while loading (4 to 8 times the memory, so smaller textures), later ETC2 or ASTC. Missing in 63 % of the Android reports on vulkan.gpuinfo.org, 2 % on Windows |

Done on 2026-12-28: no 64-bit integers and no pictures read without a format in the shaders; a card that lacks something is named with what is missing (`lacks`); the list of functions after a crash is left out on ARM64.

The reports count every device ever sent in, old ones too: they show what is missing, not how many people have it.

**ARM64 computers** (Snapdragon with Windows 11; Linux boards, Macs with Asahi)
- Today's x64 program should already start on Windows 11 for ARM, translated by the system; Qualcomm names Vulkan 1.3 for the Adreno X1. Not tried.
- Our own build works since 2026-12-28 (`build.ps1 -Arm`; where the Windows SDK has no `dbghelp.lib` for ARM64, the script makes it). SDL3.dll for ARM64 is not here, so no pads there.
- AMD's and NVIDIA's DLLs are x64 only (*from memory*): there the engine uses its own last step.
- **Testing without a device:** GitHub's ARM64 machines, see "State". No real graphics card there, so nothing about speed or picture.

**Android through GameNative and Winlator**
- Both run the *Windows* program: Wine, with Box64 or FEX translating the processor. They need no Android app, only a Windows program that asks for little (our own app is the next chapter). GameNative takes games from outside the shops too ("custom games"). It is GPL-3.0 and Winlator LGPL-2.1: read, copy nothing.
- **Snapdragon (Adreno) first:** BC textures in hardware, and the free driver Turnip has Vulkan 1.3 on the 600 series and 1.4 on the 700 series. **Mali, Xclipse, PowerVR second:** no BC textures; the two table rows above decide it, although some wrappers unpack them by themselves.
- What we can do: a profile for them (Original, Potato, half the size with our own scaling, no rays, fewer cars and people, smaller textures, at most about 1 GB on the card), start without questions, find the game beside the program, big letters in the menu, everything playable with a pad (their controls on the screen become a pad or keys). The bridges to DirectX 12 stay silent under Wine, as for Proton.
- Then a page of settings that work, and a request to testers: phone, chip, driver, the log. The game's 11 GB have to be copied to the device by its owner.
- Honest expectation: the weakest card measured here needs 20.9 ms at 720p; a strong Snapdragon may reach 30 fps (*a guess*), old phones will not.

**Old computers.** *From memory, check:* GeForce from the GTX 750 and 900 on, Radeon from the RX 400 on, Intel inside processors from the 6th generation on have Vulkan 1.3 on Windows; older Radeons (GCN) have it on Linux through Mesa. GeForce 600 and 700 (Kepler) stop at 1.2.
Since 2026-12-31 Vulkan 1.2 is enough when the driver has synchronization2, dynamic_rendering and shader_demote_to_helper_invocation (`gpu.rs`, `before`); without ray tracing, FSR 4 and DLSS there. Tried only with `DSF_VULKAN=1.2`. A card without them is named in the message at the start (`drivers.rs`). No Windows 7 and 8 (Rust itself needs 10), no 32-bit systems. For those the original game remains.

## ReDSF as an app for Android

Written on 2026-12-31 at the user's word, for their own phone. **Tried only on the virtual phone** (Android 16, x86_64, with the PC's RX 9070 behind it; the ARM build runs there through a translator). Never on a real phone, so Turnip, heat, memory and the real speed are not known.

`python rebase/engine/android/check.py [NEW.apk]` tries it on the virtual phone. `python rebase/engine/android/build.py OUT.apk --extra FOLDER` (about 80 s) makes one signed APK of 2.4 GB for arm64 and x86_64. **It holds the game's files, so it is for the owner of the copy only**: it is never published, and the script refuses to write it into the repository.

| What | How |
|---|---|
| Program | the same `main.rs` as a library (`android/Cargo.toml`), started by winit's `android_main`; `Game.java` (in `rebase/engine/android/java`) hides the bars, asks questions, shares the log |
| Files of the game | read out of the APK where they lie, not compressed (`bundle.rs`). Python's `zipfile` turns to ZIP64 above 2 GB, which Android does not read, so `build.py` writes the ZIP itself; 4 GB is the limit |
| Android | 13 or newer. `targetSdkVersion` stays 34: from 35 on the bars lie over the picture, from 36 on the way back is no key |
| Vulkan 1.3 | on Adreno from Turnip, the open driver of Mesa, which comes along and is loaded by libadrenotools (`system/android.rs`). The word `system` in `driver.txt` in the app's folder takes the phone's own driver. Other cards (Mali, Xclipse) use their own and need BC textures, see the table above |
| Fingers | `touch.rs` (where, tested without a phone), `fingers.rs` (drawn): a stick under the left thumb, buttons on the right, the rest turns the camera. `DSF_TOUCH=1` shows them on a PC |
| Sound | AAudio; it rests while the app is not on the screen |
| Settings, logs | `Android/data/io.github.redsf/files`, seen by a computer on the cable. After a crash the next start offers to share the log |
| Picture | begins with Original, Potato (50 %); safe options mean the same there |

**Traps**
- Android stops the app at every step until the thread of the game has heard of it. Whoever waits for an answer there without listening never sees the question (the app hung at the start after a crash). `phone::say` listens meanwhile, also to fingers: one that nobody takes for 5 s counts as a hang.
- An APK signed with another key does not install over the old one. The key is `~/.android/redsf.keystore`, made at the first build.
- After a large install `adb` is away for a moment, and `adb shell` fails without a word: look at its answer.

**The parts of `--extra`** (made on 2026-12-31 in `C:\Android`, not in the repository): `libvulkan_freedreno.so` from Mesa 26.3.3 (MIT; NDK 30, `meson setup --cross-file` with `-Dplatforms=android -Dplatform-sdk-version=34 -Dandroid-stub=true -Dvulkan-drivers=freedreno -Dfreedreno-kmds=kgsl -Dgallium-drivers= -Dllvm=disabled`, needs winflexbison and glslang), `libadrenotools.so`, `libhook_impl.so` and `libmain_hook.so` from libadrenotools 8fae8ce (BSD-2-Clause).

## Order

1. **Window, devices and sound:** done. The window went to winit instead of SDL3 (the user's word, 2026-12-28), pads, wheels and the sound outside Windows to SDL3.
2. **Linux:** done as far as it goes without a real one. Next: a tester, or a USB stick, with a real card: speed, sound, pads, full screen; then the Steam Deck.
3. **NVIDIA:** written, needs a tester with a GeForce: `shots.py` there and here, side by side; DLSS; the dots from "State". Then DLSS frame generation, Ray Reconstruction (it needs the whole light with its noise, not only a part) and Reflex by `VK_NV_low_latency2` beside Anti-Lag 2.
4. **FSR 4 through Vulkan** instead of DirectX 12 (SDK 2.4, `GRAPHICS.md`, "AMD"): it saves the way there and back and works on Linux.
5. **Weak computers.** The goal of 60 fps at 720p in Original is reached on the card above (12 ms, 2026-12-28). Modern has the step Potato (at first called Lowest) since 2026-12-28: 37 instead of 50 ms, so 27 fps; the shapes (9.7 ms), reflections (4.8), rays (7.4), smoothing (8) and lens (4) are what is left. Where the time goes there: `--frames 60` with `DSF_GPU`. Ideas: a shorter view, fewer cars and people by the time of the processor, BC textures as they are; the first start asks for nothing and chooses the quality by a short measurement.
6. **Strong computers.** Max and more: `GRAPHICS.md`, "Cinematic Ultra"; more than one generated picture; HDR is there; screens of 21:9 and 32:9, 4K and 8K were not tried.
7. **ARM64, old devices, Android:** the section above. First its table (it helps old computers as well), then the ARM64 build with GitHub's machines, then the profile for them together with point 5, then testers with GameNative and Winlator. Pads and SDL3 (point 1) come before Android.

## VR

The user's wish of 2026-12-28. The headset is a Meta Quest 3. **Written, put aside at the user's word on 2026-12-28** (`src/xr.rs`, both eyes in `render.rs`). It works with a pretended headset only (`--vr pretend`, `--shot p.png --vr`): both eyes, the seat, the sheet with menu and instruments, no Vulkan errors, about 10 ms of the card's time for both eyes; never tried with a real one. Left: the cabin seen from the seat is nearly black in both styles (raising the baked shade and an even light for materials marked `inside` only gave bright patches, taken out again: most of the panels do not carry that mark); the structures of `xr.rs` are not compared with the official headers yet (`layouts()` there prints ours; the headers have to be downloaded: ask); a runtime has to be installed for the Quest 3 (Meta Horizon Link, or SteamVR with Steam Link). The plan, after reading our own code:

- **Through OpenXR**, one interface for Quest (Link, Air Link), SteamVR, Index, Pico and so on. The runtime is a DLL of the headset's maker and can be asked directly (`xrNegotiateLoaderRuntimeInterface`), so nothing has to be downloaded.
- **This computer:** SteamVR is not installed, only leftovers of its folder are there. The runtime set as active is Meta's, but its folder is gone (looked up on 2026-12-28), so an OpenXR program would find none until SteamVR or Meta's program sets itself. That is a system setting: the user's to change. No headset was connected.
- **What has to change:**
  1. `gpu.rs` (`start`): the runtime says which extensions of Vulkan it needs and which card; they go into the instance and the device.
  2. A module `xr`: session, the two pictures of the headset, the time a picture will be shown, places of the head and the eyes.
  3. `render.rs` (`begin`, `camera`): a view that is not symmetrical, from a matrix instead of "eye, at, angle". What is kept from the picture before (`Last`, smoothing, exposure) once for each eye: at first two `Screen`s.
  4. The camera: the driver's eyes (seat and steering wheel are known, `Seat` in `cars.rs`), turned by the head; no tilt and shake of the chase camera. The level horizon can be switched on.
  5. Menu, instruments and hints on a sheet in the room, not on the glass.
  6. Shift: a dark frame while flying, and no quick flights, against sickness.
- **Off in VR:** frame generation, motion blur, focus, DLSS 5, dark frame, film grain. Start with Original: 90 pictures a second for two eyes leave 11 ms for both; Original takes 1.3 to 9.9 ms for one picture at 2560 x 1440, Modern 3.3 to 11.5.
- **Order:** both eyes standing in the car, then driving, then the menu, then Modern. **Tests** without a headset: SteamVR's null driver (from memory, check), and a picture of both eyes with `--shot`.
