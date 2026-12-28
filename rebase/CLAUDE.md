# Rebase (formerly remaster): a new engine for Driver: San Francisco (fan project)

Shared rules: `../CLAUDE.md`. Goal: an engine that reads the files of the user's own PC 1.04 copy, with the original missions in Lua. Model: BL2_ReBased.
The user is still finding out **whether it is worth it**: cheap tries before architecture.

| Folder | What is there | State |
|---|---|---|
| `engine/` | **the engine**: Rust and Vulkan, an ordinary program for Windows and Linux (`play.bat`) | the whole city, 150 cars, three styles, six levels of quality and Custom, a menu (Esc), a free camera, night, rain and snow in every style, storm, sea, damage, the game's sounds and music, traffic, people, police, the ram, Shift, tokens, garages, mods (2026-12-28). Resume from `../TODO.md` (the plan) and `engine/README.md`; then only the one file of the subject beside it: `CONTROLS.md`, `SYSTEMS.md`, `PICTURE.md`, `WORLD.md` or `MODS.md` |
| `compare/` | the real game and our engine side by side, MCP `dsf-pair`; `shots.py` guards the engine's picture without the game | picture finished, driving next: `compare/README.md` |
| `film/` | replays, a film editor in the engine (from the menu), recording for YouTube and TikTok, Original beside Modern; MCP `dsf-film`; editing in the free DaVinci Resolve through its Console, own MCP `dsf-resolve`, how to: the skill `davinci-resolve` | written 2026-12-27, not judged: `film/README.md` |
| `code/` | **how the game's program does it**: `Driver.exe` as a searchable database with names, the running game under the same names, Ghidra; MCP `dsf-code`, `ghidra` | works since 2026-12-27; `lua_map` read the whole Lua of the running game (72 710 values, 1895 functions with the makers' names), `live` and `first_calls` work with it too. To do: `code/README.md`, "Next". Naming with Haiku agents was tried on 2026-12-27: one guess in five is wrong. Since 2026-12-28 `others.py` searches what other people wrote (documents, mods, the forum) under the same addresses |
| `physics/` | a logger of the game's physics, MCP `dsf-physics`, how the game drives | works; `record.bat` not yet tried with the game |
| `ui/` | the game's interface read from its files: `scenes.py` (pages, objects, animations, `draw` to a picture), `check.py` (all packages); the pattern for `engine/src/scenes.rs` | works since 2026-12-28; what is played in the engine: `../TODO.md`, "New wishes" |
| `missions/` | the original Lua scripts on stand-ins; `luaread.py` writes them as readable text; `save.py` reads the user's save | mission 1 runs to its end |
| `telemetry/` | crash reports and numbers from the program to Discord, only after a yes: the server between them (Cloudflare) and its test | on since 2026-12-28, reaches players with the next release: `telemetry/README.md` |
| `release.py` | the packages for a release on GitHub; the other systems are built there (`.github/workflows/build.yml`) | 0.1.2 of 2026-12-28 |
| `common/` | shared by the scripts above: `paths.py` (places), `game.py` (start, stop, saves), `cpp.py` (32-bit builds), `stdio_mcp.py` (MCP servers and their tests), `inject.h`, `fake_game.h` | |
| `FORMATS.md` | everything known about the game's files | |
| `lib/` | copies of other people's code (driversf-forza, only the part that is used; worldlod from dsf-enhanced; Lua 5.1.2; all MIT) | |

**The user's order:** picture 1:1 (finished), driving 1:1, Modern "that looks as it should in 2026" (written 2026-12-26 and 27), then traffic. **New on 2026-12-28:** keys, mouse and pads (written, pads not judged), VR (put aside, works with a pretended headset; `engine/SYSTEMS.md`), wheels, gears by hand and Hall keyboards (written, not judged, no real wheel or such keyboard tried) and a photo mode (written, not judged; `engine/CONTROLS.md`), the menu in a new order (written, not judged; `engine/README.md`), Linux, macOS, ARM64, NVIDIA and Intel (written on 2026-12-28, tried only on this computer; `engine/SYSTEMS.md`, "State"), then what LARecomp has and we have not (`../TODO.md`), Android through GameNative and Winlator. The user has not judged the finished Original and the whole of the new Modern yet.

**Tests:** `python rebase/test.py [rust|film|lua|code|compare|logger] [--changed] [--save]`, everything in about 50 s. The numbers to compare with are in `test.json`.
A new script uses `common/`: no own paths, no own process or pipe code, no own MCP protocol. Python packages: `requirements.txt`.

## Rules

- The game's folder is read only. Data from the game is in `.gitignore` and never goes to the repository. Exception at the user's request: finished comparison pictures in `compare/images/`.
- Do not publish decompiled code or Ubisoft's scripts, not a line of them, also not in documents. Do not use prototypes from X360 devkits or their symbols.
- Before using someone else's code check its licence and write down the source.
- Mark every finding about a format: confirmed on files / from someone else's documentation / guess.
- Only the Rust engine is developed. The HTML version is gone for good (user, 2026-12-27); it is in the git history up to `c7cefd9`.
- **How the game does something is looked up, not guessed**: `code/README.md`, "Which tool for which question". What is understood goes into `code/names.txt` at once.

## Decisions and findings

- **Other people's libraries are allowed in the engine, all of them** (the user, 2026-12-28). Until then there were none; the reason in the first commit of the engine (2026-12-25) was "nothing to download, one small exe", and nothing shows that the user had asked for it. SDL3 (pads, wheels, sound outside Windows), winit (window, keys, mouse), rfd (the system's questions and folder windows), NRD and DLSS: `engine/SYSTEMS.md`, "Libraries".
  **NVIDIA's licence "RTX SDKs" was accepted by the user on 2026-12-28** for NRD and DLSS. Their files never go to the repository; `NRD.dll` and (since 2026-12-28) `nvngx_dlss.dll` with the licence text go into the released package (the user's word).
  What stays: read the licence first and write down the source; it must fit a public repository (no GPL code in ours); name every other download before it (what, from where, how big); files that may not be passed on (NVIDIA, AMD) stay out of the repository.
- **The engine's licence is `LICENSE.md`** (the user, 2026-12-28): own use and own changes, proposals welcome; no publishing, nothing commercial, no use of the code for anything else; it may change. Until then there was none. It goes into every package (`release.py`). MIT parts in `lib/` keep theirs.
- The engine is in Rust and Vulkan 1.3 (2026-12-26). Vulkan is recommended to stay (`engine/SYSTEMS.md`). Shaders need the Vulkan SDK (`%USERPROFILE%\VulkanSDK`, installed without registry entries).
- The Windows SDK 10.0.26100 is installed since 2026-12-27 (the user's wish: no Windhawk any more). C++ is built with Visual Studio 18 (`common/cpp.py`), Rust through `engine/build.ps1`.
- Installed on 2026-12-27 with the user's consent: `flip-evaluator` 1.7 (NVIDIA FLIP, BSD-3: what of a difference the eye notices; the fourth column of `compare/` and `shots.py`) and `capstone` 5.0.9 (BSD: `code/asm.py`).
- Looked at, not installed, each needs the user's consent: `etcpak` or `ispc_texcomp` (texture compression for `engine/hd.py`; licences not checked), Tracy and Radeon GPU Profiler (where a frame's time goes).
  Not worth it: the official MCP SDK (`common/stdio_mcp.py` is small and has no dependencies), `ash` (`vk.rs` is made from the headers and works).
- Console versions (descriptions and code read on 2026-12-25, nothing was run): BallisticOK/DriverSFRecomp and YottaImoto/DRVSF-NX are recompilations of the X360 version (machine code rewritten as C++, without names), not readable sources. They need an X360 copy.
  DRVSF-NX (GPL-3.0, do not copy code) describes functions of roads and collisions (BSP) and of planning AI driving in `app/src/cpu/dsf_native_hooks.cpp`. For physics the first choice is the PC `Driver.exe` (`code/`).
  **Are the PS3 and X360 versions of use for reverse engineering?** (the user's question, 2026-12-28) Hardly: the PC program is the whole game, runs beside our tools, and its own classes have no names left (the 800 names in it belong to the network, sound and menu libraries); the X360 one has none either, as the two projects show. The PS3 program was not looked at. One real use: a picture to measure our style Console against, which now follows only a mod. Only from discs of the user's own.
- Removed on 2026-12-27 at the user's word, because nothing used them: MCP `rea` and x64dbg with our server for it (in the git history up to `937f2e2`, `rebase/physics/x32dbg`). Who writes a field: `uses` of `dsf-code`.
- dsf-linux cannot be forked: no licence, the engine exists only as binaries (2026-12-25).

## Not tried with the running game yet

"The same place in the real game" in the engine's menu, `physics/record.py`. `compare/` and `code/` were tried on 2026-12-27.

The user's collection of 2026-12-28 (60 mods, tools, patches and trainers, the forum of drivermadness.net) was read and moved to the Recycle Bin at the user's word; its texts are whole in `others.db` (`code/README.md`), the list with what is safe: `python code/others.py read small-mods COLLECTION.md`. New downloads go to `mods-inbox/` in the main folder, which is not in the repository: **never run anything from it**, and never copy code without a licence.
