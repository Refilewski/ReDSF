# Rebase (formerly remaster): a new engine for Driver: San Francisco (fan project)

Shared rules: `../AGENTS.md`. Goal: an engine that reads the files of the user's own PC 1.04 copy, with the original missions in Lua. Model: BL2_ReBased.
The user is still finding out **whether it is worth it**: cheap tries before architecture.

| Folder | What is there | State |
|---|---|---|
| `engine/` | **the engine**: Rust and Vulkan, an ordinary program for Windows and Linux (`play.bat`) | the whole city, 150 cars, three styles, six levels of quality and Custom, a menu (Esc), a free camera, night, rain and snow in every style, storm, sea, damage, the game's sounds and music, traffic, people, police, the ram, Shift, tokens, garages, mods (2026-12-28). Resume from `../docs/TODO.md` (the plan) and `../docs/engine.md`; then only the one file of the subject: `../docs/CONTROLS.md`, `../docs/SYSTEMS.md`, `../docs/PICTURE.md`, `../docs/WORLD.md` or `../docs/MODS.md` |
| `compare/` | the real game and our engine side by side, MCP `dsf-pair`; `shots.py` guards the engine's picture without the game | picture finished, driving next: `../docs/compare.md` |
| `film/` | replays, a film editor in the engine (from the menu), recording for YouTube and TikTok, Original beside Modern; MCP `dsf-film`; editing in the free DaVinci Resolve through its Console, own MCP `dsf-resolve`, how to: the skill `davinci-resolve` | written 2026-12-27, not judged: `../docs/film.md` |
| `code/` | **how the game's program does it**: `Driver.exe` as a searchable database with names, the running game under the same names, Ghidra; MCP `dsf-code`, `ghidra` | works since 2026-12-27; `lua_map` read the whole Lua of the running game (72 710 values, 1895 functions with the makers' names), `live` and `first_calls` work with it too. To do: `../docs/code.md`, "Next". Naming with Haiku agents was tried on 2026-12-27: one guess in five is wrong. Since 2026-12-30 `record.py` and `tape.py` record what functions and scripts of the running game do. Since 2026-12-28 `others.py` searches what other people wrote (documents, mods, the forum) under the same addresses |
| `physics/` | a logger of the game's physics, MCP `dsf-physics`, how the game drives | works; `record.bat` not yet tried with the game |
| `ui/` | the game's interface read from its files: `scenes.py` (pages, objects, animations, `draw` to a picture), `check.py` (all packages); the pattern for `engine/src/scenes.rs` | works since 2026-12-28; what is played in the engine: `../docs/TODO.md`, "New wishes" |
| `missions/` | the original Lua scripts on stand-ins; `luaread.py` writes them as readable text; `save.py` reads the user's save | mission 1 runs to its end |
| `telemetry/` | crash reports and numbers from the program to Discord, only after a yes: the server between them (Cloudflare) and its test | on since 2026-12-28, in the hands of players since 0.1.2 r1: `../docs/telemetry.md` |
| `sdk/` | `mod.bat`, which starts the tools for mods in the engine (`engine/src/sdk.rs`); `films/`: example films, built into the program; cars come from `../../uni-ReDSF`, a repository of its own | works since 2026-12-29: `../docs/SDK.md` |
| `release.py` | the packages for a release on GitHub; the other systems are built there (`.github/workflows/build.yml`) | 0.1.5 of 2026-12-29 |
| `common/` | shared by the scripts above: `paths.py` (places), `game.py` (start, stop, saves), `cpp.py` (32-bit builds), `stdio_mcp.py` (MCP servers and their tests), `inject.h`, `fake_game.h` | |
| `../docs/FORMATS.md` | everything known about the game's files | |
| `lib/` | copies of other people's code (driversf-forza, only the part that is used; worldlod from dsf-enhanced; Lua 5.1.2; all MIT) | |

**Tests:** `python rebase/test.py [rust|film|lua|code|compare|logger] [--changed] [--save]`, everything in about 50 s. The numbers to compare with are in `test.json`.
A new script uses `common/`: no own paths, no own process or pipe code, no own MCP protocol. Python packages: `requirements.txt`.

## Rules

- The game's folder is read only. Data from the game is in `.gitignore` and never goes to the repository. Exception at the user's request: finished comparison pictures in `compare/images/`.
- Do not publish decompiled code or Ubisoft's scripts, not a line of them, also not in documents. Do not use prototypes from X360 devkits or their symbols.
- Before using someone else's code check its licence and write down the source.
- Mark every finding about a format: confirmed on files / from someone else's documentation / guess.
- Only the Rust engine is developed. The HTML version is gone for good (user, 2026-12-27); it is in the git history up to `c7cefd9`.
- Never run anything from `mods-inbox/`. No GPL code in ours (DRVSF-NX is GPL-3.0: read, do not copy). Files of NVIDIA and AMD that may not be passed on stay out of the repository. Name every download before it.
- Decisions and findings, with dates: `../docs/decisions.md`. Read it before choosing a library, a tool or a source; new ones go there.
- **How the game does something is looked up, not guessed**: `../docs/code.md`, "Which tool for which question". What is understood goes into `code/names.txt` at once.
