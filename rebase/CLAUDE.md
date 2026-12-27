# Rebase (formerly remaster): a new engine for Driver: San Francisco (fan project)

Shared rules: `../CLAUDE.md`. Goal: an engine that reads the files of the user's own PC 1.04 copy, with the original missions in Lua. Model: BL2_ReBased.
The user is still finding out **whether it is worth it**: cheap tries before architecture.

| Folder | What is there | State |
|---|---|---|
| `engine/` | **the engine**: Rust and Vulkan, an ordinary program (`play.bat`) | the whole city, 150 cars, three styles (F2), six levels of quality, a menu (Esc), a free camera, night, rain and snow in every style, storm, sea, damage, the game's sounds and music, traffic and people. Resume from `engine/README.md` |
| `compare/` | the real game and our engine side by side, MCP `dsf-pair`; `shots.py` guards the engine's picture without the game | picture finished, driving next: `compare/README.md` |
| `film/` | replays, a film editor in the engine (keys G and J), recording for YouTube and TikTok, Original beside Modern; MCP `dsf-film`; editing in the free DaVinci Resolve through its Console, own MCP `dsf-resolve`, how to: the skill `davinci-resolve` | written 2026-12-27, not judged: `film/README.md` |
| `physics/` | a logger of the game's physics, MCP `dsf-physics`, how the game drives | works; `record.bat` not yet tried with the game |
| `missions/` | the original Lua scripts on stand-ins | mission 1 runs to its end |
| `release.py` | the zip for a release on GitHub | 0.1.1 of 2026-12-27; Discord waits for the number of an application |
| `common/` | shared by the scripts above: `paths.py` (places), `game.py` (start, stop, saves), `cpp.py` (32-bit builds), `stdio_mcp.py` (MCP servers and their tests), `inject.h`, `fake_game.h` | |
| `FORMATS.md` | everything known about the game's files | |
| `lib/` | copies of other people's code (driversf-forza, only the part that is used; worldlod from dsf-enhanced; Lua 5.1.2; all MIT) | |

**The user's order:** picture 1:1 (finished), driving 1:1, Modern "that looks as it should in 2026" (written 2026-12-26 and 27), then traffic. The user has not judged the finished Original and the whole of the new Modern yet.

**Tests:** `python rebase/test.py [rust|film|lua|compare|logger|x32dbg] [--changed] [--save]`, all but x32dbg in about 50 s. The numbers to compare with are in `test.json`.
A new script uses `common/`: no own paths, no own process or pipe code, no own MCP protocol. Python packages: `requirements.txt`.

## Rules

- The game's folder is read only. Data from the game is in `.gitignore` and never goes to the repository. Exception at the user's request: finished comparison pictures in `compare/images/`.
- Do not publish decompiled code or Ubisoft's scripts. Do not use prototypes from X360 devkits or their symbols.
- Before using someone else's code check its licence and write down the source.
- Mark every finding about a format: confirmed on files / from someone else's documentation / guess.
- Only the Rust engine is developed. The HTML version is gone for good (user, 2026-12-27); it is in the git history up to `c7cefd9`.

## Tools for the game's code

| Question | Tool |
|---|---|
| read or name a function in `Driver.exe` | MCP `ghidra` (below) |
| who writes to this address in the running game | MCP `x32dbg` (`physics/x32dbg`, how to: the skill `driver-sf`). Its test without the game passes; **not tried with the game** |
| measure driving | logger, MCP `dsf-physics` |
| any other binary | MCP `rea` (analyses the file from scratch each time) |

**x32dbg first, then Ghidra** (user, 2026-12-27) when the question is what writes a value or which code runs: find it in the running game, then read that function in Ghidra. First tasks: scraping along a wall, the wheel after a hard front hit (`engine/README.md`, "Next").

**Ghidra** (bethington/ghidra-mcp 7.2.0, Apache-2.0, project `dsf`): first `physics/ghidra/server.ps1` (about 5 s, no window, 127.0.0.1 only), then `connect_instance project=dsf` and `get_functions function=0x… fields=decompiled_code,callers`.
The end: `server.ps1 -Stop` (saves) or `-Stop -Discard`. While it runs, `decompile.ps1` cannot open the project.
**Do not use `--expose facade`**: it turns an unknown tool name into a similar one, and that is how `decompile_function` deleted a function (`delete_function`). A copy of the project from before: `%USERPROFILE%\ghidra\dsf-kopia-2026-12-25`.

## Decisions and findings

- The engine is in Rust and Vulkan 1.3 without other people's libraries (2026-12-26). Shaders need the Vulkan SDK (`%USERPROFILE%\VulkanSDK`, installed without registry entries).
- The Windows SDK 10.0.26100 is installed since 2026-12-27 (the user's wish: no Windhawk any more). C++ is built with Visual Studio 18 (`common/cpp.py`), Rust through `engine/build.ps1`.
- Installed on 2026-12-27 with the user's consent: `flip-evaluator` 1.7 (NVIDIA FLIP, BSD-3: what of a difference the eye notices; the fourth column of `compare/` and `shots.py`) and `capstone` 5.0.9 (BSD: `physics/asm.py`, instead of dumpbin; writes the game's constants beside the code).
- Looked at, not installed, each needs the user's consent: `etcpak` or `ispc_texcomp` (texture compression for `engine/hd.py`; licences not checked), Tracy and Radeon GPU Profiler (where a frame's time goes).
  Not worth it: the official MCP SDK (`common/stdio_mcp.py` is small and has no dependencies), `ash` (against the decision above).
- Console versions (descriptions and code read on 2026-12-25, nothing was run): BallisticOK/DriverSFRecomp and YottaImoto/DRVSF-NX are recompilations of the X360 version (machine code rewritten as C++, without names), not readable sources. They need an X360 copy.
  DRVSF-NX (GPL-3.0, do not copy code) describes functions of roads and collisions (BSP) and of planning AI driving in `app/src/cpu/dsf_native_hooks.cpp`. For physics the first choice is the PC `Driver.exe` in Ghidra.
- dsf-linux cannot be forked: no licence, the engine exists only as binaries (2026-12-25).

## Tidying of 2026-12-27

Done: English everywhere, folders with clear names, no web version, shared code in `common/`, `test.py` in parallel, `tools/dev.py`, `compare/shots.py`. Everything passes without the game.
`compare/` was tried with the running game on 2026-12-27 (`check_mcp.py game`, 24 s: OK; pictures of seven places).
The x32dbg test passes with the MSVC build (2026-12-27); once, with other tests running beside it, attaching failed in try 8 of 8. Run it alone.
**Not tried with the running game since then:** F12, `physics/record.py`, `physics/x32dbg`.
Names of MCP servers changed (`dsf-fizyka` → `dsf-physics`, `dsf-para` → `dsf-pair`) and the tools of `x32dbg` too: they appear after a new session, and the app may ask to allow them again.

`snoopiiModMenu_1.0.0.zip` in the main folder is the user's (a Lua mod menu by someone else): never commit it, ask before moving it.
