# rebase/: the engine and its tools

Rules: `../AGENTS.md`. Read only the row you need.

| Folder | What is there | Document |
|---|---|---|
| `engine/` | the engine: Rust and Vulkan, Windows, Linux, macOS | `../docs/engine.md`, then one of `CONTROLS.md`, `SYSTEMS.md`, `PICTURE.md`, `WORLD.md`, `MODS.md` |
| `compare/` | the real game and ours side by side, MCP `dsf-pair`; `shots.py` guards the picture | `../docs/compare.md` |
| `code/` | `Driver.exe` as a searchable database with names, the running game under the same names; MCP `dsf-code`, `ghidra` | `../docs/code.md` |
| `physics/` | logger of the game's physics, MCP `dsf-physics` | `../docs/physics.md` |
| `missions/` | the original Lua scripts on stand-ins; `luaread.py` writes them as text; `save.py` reads a save | `../docs/missions.md` |
| `ui/` | the game's interface read from its files | `../docs/FORMATS.md`, "Interface" |
| `film/` | replays, film editor, recording; MCP `dsf-film`, `dsf-resolve` | `../docs/film.md` |
| `sdk/` | tools for mods, example films; cars come from `../../uni-ReDSF` | `../docs/SDK.md` |
| `telemetry/` | crash reports to Discord, only after a yes | `../docs/telemetry.md` |
| `common/` | shared by all scripts: places, start and stop of the game, saves, MCP servers | |
| `lib/` | other people's code: change nothing there | |

- A new script uses `common/`: no own paths, process, pipe or MCP code. Packages: `requirements.txt`.
- Only the Rust engine is developed. The numbers the tests compare with: `test.json`.
- Data from the game is in `.gitignore`. Exception at the user's request: finished comparison pictures in `compare/images/`.
- No prototypes or symbols from X360 devkits. No GPL code in ours (DRVSF-NX: read, do not copy). Files of NVIDIA and AMD that may not be passed on stay out of the repository. Never run anything from `mods-inbox/`.
- Every finding about a format is marked: confirmed on files, from someone else's documentation, or guess.
- Before choosing a library, a tool or a source search `../docs/decisions.md`: it may be decided already.
