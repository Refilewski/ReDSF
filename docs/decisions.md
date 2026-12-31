# Decisions and findings

What was decided and found out for the engine and its tools, with dates. What is still to be done: `TODO.md`. Rules: `../AGENTS.md` and `../rebase/CLAUDE.md`; how they read until 2026-12-31: the last chapter. **Search here for a word, do not read it whole.** Paths without a folder in front are those of `../rebase`.

## Decisions

- **2026-12-31: rules, skills, plan and memory made small** (the user: they made the AI much worse). `../AGENTS.md` is short; the skill `driver-sf` became several small ones; `TODO.md` is a list of tasks and each task has a file in `tasks/`; after a task only the plan is updated, everything else runs when the user types `/finish`. The old words stand in the last chapter here
- **2026-12-31: GitHub builds nothing for now** (the user: the time for Actions is used up). Building and testing is done on the user's computer until they say otherwise
- **2026-12-31, the user:** no key of our own for updates and no certificate for Windows for now; a release when something is ready; Mustang's repositories only to look things up (`code.md`)

- **What not to do** (two reviews of 2026-12-30, which the user told the AI to follow): no `cargo fmt` over everything (18 757 lines become 98 532 and every comparison with the history is lost), no splitting of long functions only for their length, no exchange of numbers like `0.392699` for constants of Rust (they may be the game's own), no rewriting in C++, no force push over xob0t's commits, no refresh of `rebase/lib` only because its source moved, no code out of DriverSFDecomp; `slider.html` stays (README and `gallery.py` use it). Of `rebase/lib/worldlod` only the readers are left, the rest was used by nothing
- **2026-12-30: good things that are not 1:1 go to "Beyond the original"** (the user: "rzeczy które nie są 1:1 w grze a zrobili i są spoko mają tam trafiać"): a page of switches in the menu, all off by default (`WORLD.md`, rule 13 of `../AGENTS.md`). It began with five from the closed pull requests 3, 4, 6 and 7. This loosens the decision below for what others have already made; new things that the original lacks are still not started by ourselves.
- **2026-12-29: nothing is built that the original does not have** (the user: "Nie robimy niczego czego w oryginale nie ma"), said when settings for the camera in the menu were offered. What is there already stays; part 2 of `TODO.md` rests until the user asks for a point of it.
- **Pull request 7 of naymapl** (2026-12-30, the user: 1:1 with the game, put the changes in, close, do not merge): everything was taken but the mouse. Measured in the running original: the mouse up and down moves nothing there, and the jump at a quick move is its own (`CONTROLS.md`). Since the same day it is a switch, off by default (above).
- **Pull request 6 of naymapl** (closed 2026-12-29 at the user's word, not taken, no comment written): the panel of a token says "Unlock a movie challenge" (221886) until the tenth, where 246418 is translated like 236302. Right: the texts are the same in French, Spanish and Polish. Not right: German is no such case ("FILMHERAUSFORDERUNG-FREISCHALTUNG"), so three languages and not four, unless Russian is one (not in our copy of the game). The original always shows 246418 (0x6D1E60), so the change is on purpose **not 1:1**.
- **Other people's libraries are allowed in the engine, all of them** (the user, 2026-12-28). Until then there were none; the reason in the first commit of the engine (2026-12-25) was "nothing to download, one small exe", and nothing shows that the user had asked for it. SDL3 (pads, wheels, sound outside Windows), winit (window, keys, mouse), rfd (the system's questions and folder windows), NRD and DLSS: `SYSTEMS.md`, "Libraries".
  **NVIDIA's licence "RTX SDKs" was accepted by the user on 2026-12-28** for NRD and DLSS. Their files never go to the repository; `NRD.dll` and (since 2026-12-28) `nvngx_dlss.dll` with the licence text go into the released package (the user's word).
  What stays: read the licence first and write down the source; it must fit a public repository (no GPL code in ours); name every other download before it (what, from where, how big); files that may not be passed on (NVIDIA, AMD) stay out of the repository.
- **The engine's licence is `../rebase/LICENSE.md`** (the user, 2026-12-28): own use and own changes, proposals welcome; no publishing, nothing commercial, no use of the code for anything else; it may change. Until then there was none. It goes into every package (`release.py`). MIT parts in `lib/` keep theirs.
- **2026-12-29:** mods may have scripts (the user: Rust, C, C++, C#, Lua and so on; consent to the downloads the same day). Two closed rooms: Luau through `mlua` 0.12.3, WebAssembly through `wasmi` 2.0.6; the Rust target `wasm32-unknown-unknown` is installed. Never `.dll`. Scripts read a copy and leave orders, they never hold a part of the engine (`SDK.md`, "Scripts").
- **2026-12-29:** the importer of cars is a repository of its own beside this one, `../uni-ReDSF` (the user), called uni-ReDSF, "ReDSF unified importer", formerly redsf-cars; shown as the first mod for ReDSF. Public at https://github.com/Refilewski/UNI-ReDSF under MIT (the user: anybody may take the code, the author has to be named). The tools for mods are commands of the engine (`--mod`), so players need no Python. Shaders with buffer addresses: the promised alignment has to be the real one (GPU-AV: 9093 errors, 0 after the repair).
- **2026-12-29:** the importer writes what a car is like for real, not numbers of Driver; the engine turns it into handling. So nothing of Driver stands in a mod. It opens no encrypted files. For GTA V the layout was read in rage-formats (Unlicense) and Torqsmith (MIT part); CodeWalker (no licence), Sollumz and ForzaTech-extraction-tools (GPL) were not used.
- **2026-12-29:** the rules for every AI stand in one file, `../AGENTS.md`, here and in uni-ReDSF (the user); `../CLAUDE.md` only takes it in and adds what is for Claude Code alone. The numbers of the rules stayed. There is no `HANDOFF.md`: state and plan stand only in `TODO.md`, "In progress".
- The engine is in Rust and Vulkan 1.3 (2026-12-26). Vulkan is recommended to stay (`SYSTEMS.md`). Shaders need the Vulkan SDK (`%USERPROFILE%\VulkanSDK`, installed without registry entries).
- The Windows SDK 10.0.26100 is installed since 2026-12-27 (the user's wish: no Windhawk any more). C++ is built with Visual Studio 18 (`common/cpp.py`), Rust through `engine/build.ps1`.
- Installed on 2026-12-27 with the user's consent: `flip-evaluator` 1.7 (NVIDIA FLIP, BSD-3: what of a difference the eye notices; the fourth column of `compare/` and `shots.py`) and `capstone` 5.0.9 (BSD: `code/asm.py`).
- Installed on 2026-12-29 with the user's consent: `frida` 17.32.3 (wxWindows Library Licence; `code.md`, "Frida"). Looked at the same day: SafetyHook (BSL-1.0) and MinHook (BSD) if the bridge ever needs hooks at any function; Unicorn is GPL-2, not for us; banteg/crimson does the same work for another game, but no licence was found: read the method, take no code.
- Looked at, not installed, each needs the user's consent: `etcpak` or `ispc_texcomp` (texture compression for `engine/hd.py`; licences not checked), Tracy and Radeon GPU Profiler (where a frame's time goes).
  Not worth it: the official MCP SDK (`common/stdio_mcp.py` is small and has no dependencies), `ash` (`vk.rs` is made from the headers and works).
- Console versions (descriptions and code read on 2026-12-25, nothing was run): BallisticOK/DriverSFRecomp and YottaImoto/DRVSF-NX are recompilations of the X360 version (machine code rewritten as C++, without names), not readable sources. They need an X360 copy.
  DRVSF-NX (GPL-3.0, do not copy code) describes functions of roads and collisions (BSP) and of planning AI driving in `app/src/cpu/dsf_native_hooks.cpp`. For physics the first choice is the PC `Driver.exe` (`code/`).
  **Are the PS3 and X360 versions of use for reverse engineering?** (the user's question, 2026-12-28) Hardly: the PC program is the whole game, runs beside our tools, and its own classes have no names left (the 800 names in it belong to the network, sound and menu libraries); the X360 one has none either, as the two projects show. The PS3 program was not looked at. One real use: a picture to measure our style Console against, which now follows only a mod. Only from discs of the user's own.
- Removed on 2026-12-27 at the user's word, because nothing used them: MCP `rea` and x64dbg with our server for it (in the git history up to `937f2e2`, `rebase/physics/x32dbg`). Who writes a field: `uses` of `dsf-code`.
- dsf-linux cannot be forked: no licence, the engine exists only as binaries (2026-12-25).

## The user's order

**The user's order:** picture 1:1 (finished), driving 1:1, Modern "that looks as it should in 2026" (written 2026-12-26 and 27), then traffic. **New on 2026-12-28:** keys, mouse and pads (written, pads not judged), VR (put aside, works with a pretended headset; `SYSTEMS.md`), wheels, gears by hand and Hall keyboards (written, not judged, no real wheel or such keyboard tried) and a photo mode (written, not judged; `CONTROLS.md`), the menu in a new order (written, not judged; `engine.md`), Linux, macOS, ARM64, NVIDIA and Intel (written on 2026-12-28, tried only on this computer; `SYSTEMS.md`, "State"), then what LARecomp has and we have not (`TODO.md`), Android through GameNative and Winlator. The user has not judged the finished Original and the whole of the new Modern yet.

## Not tried with the running game yet

"The same place in the real game" in the engine's menu, `physics/record.py`. `compare/` and `code/` were tried on 2026-12-27.

The user's collection of 2026-12-28 (60 mods, tools, patches and trainers, the forum of drivermadness.net) was read and moved to the Recycle Bin at the user's word; its texts are whole in `others.db` (`code.md`), the list with what is safe: `python code/others.py read small-mods COLLECTION.md`. New downloads go to `mods-inbox/` in the main folder, which is not in the repository: **never run anything from it**, and never copy code without a licence.

## Rules and where they come from

The rules word for word as they stood until 2026-12-31, with the dates of the user's decisions. What binds now is the shorter `../AGENTS.md`, with the same numbers; this is for the question why a rule is there.

#### ReDSF: a new engine for Driver: San Francisco, and tools for the original game

These are the rules for every AI that works here (Claude Code, Codex, ChatGPT, local models), and the only place where they stand. **Before work in `rebase/` read `rebase/CLAUDE.md` too**, whichever AI you are.

##### What this is

- ReDSF is a fan-made engine (Rust, Vulkan 1.3, GLSL) that reads the files of the player's own PC 1.04 copy of Driver: San Francisco, plus tools that run and measure the original beside it.
- Original must match the 2011 game in picture and driving, proven by measurement. Console is the picture of the console versions. Modern is meant to differ (ray tracing, weather, night).
- There are no missions or story in the engine yet. The plan and its order: `TODO.md`.
- Cars of other games come from uni-ReDSF (`../uni-ReDSF`), a separate MIT repository. The engine itself is not open source: `rebase/LICENSE.md`.

##### Most important

1. The repository is public. Never commit game files, anything made from them, decompiled code or Ubisoft's scripts.
2. The game's folder is read only. Copy the saves before every start of the game.
3. Look up how the original does something, do not guess. "1:1" needs a test with numbers.
4. No GPL code. Check the licence and write down the source before using anyone's code.
5. Commits, pushes and downloads only with the user's consent.
6. Say what was not tested. Without the game or the user's PC, write "not measured yet".

"Rule 10" and the like in the documents mean the numbers under "Rules" below, not these.

##### The project

Answer the user in Polish. **Everything written in the repository is in English** (user's decision, 2026-12-27).
The user has a limited quota: read only the files the request is about.

Everything is in `rebase/` (formerly remaster): the engine that reads the game's files, and the tools and MCP servers that start, drive and measure the original game. Start with `rebase/CLAUDE.md`, then `engine.md`.
**All documents lie in ``** (the user, 2026-12-28), one for each folder of `rebase/` (`engine.md`, `code.md`, `compare.md` and so on), decisions and findings in `decisions.md`. New ones go there too. Only what has to stand elsewhere does: `AGENTS.md`, `CLAUDE.md`, the skills, the main `README.md`, `rebase/LICENSE.md` and other people's documents in `rebase/lib`.
**The graphics mod for the original game is gone from here** (the user, 2026-12-28): the last version is the tag `mod-final`, a small archive of the rest (what was built, pictures, scripts) is `ReDSF-mod-2026-12-30.zip` in `Programowanie/old projects`; the folder itself went to the Recycle Bin on 2026-12-30 at the user's word. It is not developed any more, perhaps a small update one day; do not touch it without being asked.

**First command of a session: `python tools/dev.py`** (half a second: git, what is running, mods on or off, stale builds, last tests, next step).

| Command | When |
|---|---|
| `python tools/dev.py check` | after renaming something or changing documents, and before a commit: links, names of files, syntax, Polish leftovers, game data in git |
| `python tools/dev.py space` | what takes room and what of it can be made again |
| `python rebase/test.py --changed` | after a change in rebase: only the groups whose files changed |
| `python rebase/try.py [word]` | after a change in how the game plays (Shift, horn, police, changing cars): scripts played by the real code **without a graphics card, a window or sound**, in seconds. First choice before starting ReDSF or the game; a new behaviour gets a script in `rebase/compare/plays` |
| `python rebase/compare/both.py [name]` | what the original does, and whether ours does the same: one script played in both, the differences printed (`compare.md`, "One script in both"). `--again`: without the game. First choice for a question about the original's behaviour |
| `python rebase/compare/shots.py` | after a change in the engine's picture: 17 pictures against the saved ones |
| `python tools/pack.py` | when a friend who works along needs everything: repositories, tools, MCP servers, recordings, instructions in one zip, without the game, what is made from it, films and caches. `--list` only shows it |
| `python tools/redsf_bot.py` | after a push with new findings about the original game: shows what the ReDSF bot would put on Discord; `--send` sends it (rule 9) |

**What to do next: `TODO.md`.** Shared: `Driver San Francisco/` (the game), `.mcp.json`, `tools/dev.py`.
Repository: https://github.com/Refilewski/ReDSF (public since 2026-12-27: whatever is pushed, everybody sees), branch `main`. The game, copies, recordings and build results are only on the disk (`.gitignore`).
Older `undo.ps1` scripts in `_backup` of the game that look for `opennr-test` do not work any more (the folder is gone since 2026-12-30).

##### Rules

1. Nothing here depends on the mod. Copies of other people's parsers are in `rebase/lib`.
2. Delete nothing in the game's folder and change nothing: it is only read. The one exception are copies of the saves in `_backup`.
3. Before every start of the game copy the saves (`Documents\Ubisoft\Driver San Francisco`). An autosave was lost once. **Tests run with the sound of the application muted in the system** (the user, 2026-12-29), the game and ReDSF alike: only that program's own slider in the volume mixer of Windows, given back at the end (`rebase/common/mute.py`). Nothing for it goes into the engine's code or the player's settings. `game.start` does it for the game; a script that opens ReDSF calls `mute.mine()` first; when starting ReDSF by hand for a test, run `python rebase/common/mute.py ReDSF.exe` beside it. With sound only when the test is about sound: `DSF_SOUND=1`. **Never run ReDSF after a build without checking that the build was good** (2026-12-29: an old program did not know a new switch and opened the game with sound).
4. **The AI may start the original game by itself whenever it needs it, without asking** (the user, 2026-12-29), and should: a measurement in the running game comes before reading the code alone. Rule 3 stays (copy of the saves, sound muted), look first whether the user plays already, and close what you started. It drives and switches things through our tools (`dsf-pair`, `dsf-code`); the keyboard and the mouse stay the user's.
5. Downloads, commits, pushes and registry changes only with the user's consent.
6. Move unneeded files to the Recycle Bin, do not delete them for good. Keep temporary files outside the project.
7. **The plan is `TODO.md`** (the user, 2026-12-28): everything still to be done stands there and nowhere else, first what the original game has and ours has not; new wishes go there at once. **What is done from the real game stands in `DONE.md`**, with how it is known (measured, read in the program, from the files, ours); a finished point moves there.
8. **After every finished task** (the user, 2026-12-28) update `TODO.md` and `DONE.md` first, then write everything needed to resume (state, findings, the user's decisions, the next step) into the project's text documents, and into memory where the AI has one, without being asked. Then **always end the answer by reminding the user to begin anew**: `/clear` in Claude Code, `/new` in Codex, a new chat in ChatGPT. Say that the state is saved and that this is safe now, or what is still missing.
9. **Findings go to Discord in batches** (the user, 2026-12-28): what was read out of the original game (features, formats, addresses, names) is written into the documents first, as always. After the push at the end of a task run `python tools/redsf_bot.py`, look at the list, then `--send`; no need to ask for each batch. One batch a task, not one message a finding. A new chapter goes into `SOURCES` of the script. No game files, no decompiled code, no names of private people. How: `discord.md`, "The bot".
   And one message about the task itself in `#whats-new-ai` (the user, 2026-12-29): `discord.md`, "The AI's channel".
10. **The user does not judge whether something is right or wrong; the AI does, with a test** (the user, 2026-12-28). For everything that the original game has (cameras, driving, Shift, traffic, interface, sound) write a test that does the same thing in the original game and in our engine, compare them by numbers and decide from the difference whether it is 1:1. Do not ask the user for a verdict and do not leave such a thing as "not judged": it is "measured, so far apart" or "not measured yet". The tests: `compare.md`.
11. **Files made from the game's files never go into the repository or a package** (the user, 2026-12-28): also not enlarged, sharpened or repainted ones (textures, badges, icons, sounds), and not when somebody sends them. Instead write a script or a step of the program that makes them on the player's computer from the player's own copy of the game, at the installation or the first start: enlarge, scale, convert. The program works without them too. First case: the sharper makers' badges (`badges.png`, read by `Menu::badges`), for which naymapl writes the script.
12. **Either DaVinci Resolve or the ReDSF engine, never both at once** (the user, 2026-12-29): the memory of the graphics card is not enough. Record first and end the engine, then start Resolve; save and close Resolve before the engine starts again, also for a single picture (`--shot`, `--still`) or a test that draws. Look with `tasklist` first.
13. **What is not 1:1 with the game but was made and is good goes to "Beyond the original"** (the user, 2026-12-30): whoever made it (a pull request, a player, an AI), it is not thrown away and not mixed into the original's behaviour. It becomes a switch of its own on that page of the menu (`rebase/engine/src/beyond.rs`, Mods), **off by default**, with a tip that says what the original does instead, its author named, a test for on and off, and a line in `WORLD.md`, "Beyond the original". With all switches off ReDSF stays the game's. What is broken or breaks another rule here (licence, game files) does not get in.

How to work (resuming, testing in the game, finishing): the skill `driver-sf`. **An AI without skills reads `.claude/skills/driver-sf/SKILL.md` as an ordinary document.**

##### Working within limits

- Correct comes first: a wrong fix done twice costs more than a careful one.
- One task per session. For an unrelated task suggest a new chat.
- Search first, then read only the matching lines. No whole files over about 400 lines unless needed, no re-reading of unchanged files, no scan of the whole repository.
- Never load into context: build output, binaries, game data, full decompiler dumps, `rebase/lib/driversf-forza/research` as a whole. Query them with a script and print only the answer.
- Limit command output. **Do not run all tests, only those the change needs** (the user, 2026-12-29, said twice): the AI chooses which tests the change needs, `test.py --changed` or single ones; all of them only when it thinks so itself. Say which were run and which not.
- **Known errors are not checked again** (the user, 2026-12-29): a test that is known to fail and stands in `TODO.md` (now none; `rust shift` passes since 2026-12-30) is not run or looked into anew, unless the change touches that very part. Name it as known in the answer and go on.
- More than about 10 similar items: write a script.
- Small edits. No unrequested refactors. Do not paste code that is already saved in a file.
- Two failed attempts at the same fix: stop, write down what they showed, change the approach or ask.
- Subagents only when the user asks.
- Do not guess the remaining limit. Split large jobs into stages that are useful alone, most important first, and save the state in `TODO.md` after each.
- Suggest a model that fits: small or local for renames and bulk naming, mid-tier for normal features, the strongest for hard reverse engineering and engine bugs. Names from small models are guesses until checked (2026-12-27: one in five was wrong).

#### Rules of rebase/CLAUDE.md until then

- The game's folder is read only. Data from the game is in `.gitignore` and never goes to the repository. Exception at the user's request: finished comparison pictures in `compare/images/`.
- Do not publish decompiled code or Ubisoft's scripts, not a line of them, also not in documents. Do not use prototypes from X360 devkits or their symbols.
- Before using someone else's code check its licence and write down the source.
- Mark every finding about a format: confirmed on files / from someone else's documentation / guess.
- Only the Rust engine is developed. The HTML version is gone for good (user, 2026-12-27); it is in the git history up to `c7cefd9`.
- Never run anything from `mods-inbox/`. No GPL code in ours (DRVSF-NX is GPL-3.0: read, do not copy). Files of NVIDIA and AMD that may not be passed on stay out of the repository. Name every download before it.
- Decisions and findings, with dates: `decisions.md`. Read it before choosing a library, a tool or a source; new ones go there.
- **How the game does something is looked up, not guessed**: `code.md`, "Which tool for which question". What is understood goes into `code/names.txt` at once.
