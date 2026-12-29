# Decisions and findings

What was decided and found out for the engine and its tools, with dates. What is still to be done: `TODO.md`. Rules: `../AGENTS.md` and `../rebase/CLAUDE.md`. Paths without a folder in front are those of `../rebase`.

## Decisions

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
