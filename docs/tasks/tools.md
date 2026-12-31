# Tools for finding out

Old chapter: 1.12. Facts: ../code.md, ../compare.md.

- [ ] Tools for the game's code: `../code.md`, "Next"
- [ ] **Better tools for finding out** (proposed by the AI on 2026-12-29; the user the same evening: all five, and the game as fast as it goes). **The pace is done** (`../compare.md`, "One script in both"), **all five tools are written since 2026-12-30** (`../code.md`, "Recording calls"; `../compare.md`, "One script in both"). Left:
  1. [x] **Recorder of functions**: `record.py` (`../code.md`, "Recording calls"), `contact.solve` is the same in ours. Next cases: `contact.change`, `car.engine`, the tyre
  2. [~] **Recorder of the scripts' calls**: `tape.py` works in the running game (`../code.md`). Left: tape a dare and mission 1, then ask our side for the same (1.10: 243 of 323 functions are empty stand-ins)
  3. [x] **State with proof in `names.txt`**: `proof.py` (`../code.md`). Only `contact.solve` is "tested" so far, all others count as read: give a state to what is recorded next
  4. [x] **Who writes this field, live**: `writers` of `dsf-code`
  5. [x] **One table of distances**: `distances.py`
  6. [~] The same drive differs in the original itself: `record.py apart` shows it from the first beat on, because the car that waits on throttle and both brakes trembles on its wheels, each time a little differently (turning up to 0.02 rad/s). On the plate four of five drives end within 0.3 m of each other, one 4 m away. Left: a start that is the same each time
  7. [ ] Several originals at once (the user's question, 2026-12-29): not tried. The pipe of the bridge has one fixed name, `game.py` takes the newest process and closes all of them, the saves are shared, and Ubisoft Connect may refuse a second one. No lock against a second start was found under the words "mutex" and "already running". The makers of driversf-forza run two virtual machines instead (`others.py read driversf-forza research/in-game-tests.md`). With one game at 50-150 times real time the gain is small: the start and the loading are what is left
- [ ] **A small local model as a helper** (the user, 2026-12-28: "instalujemy"): it names functions of `Driver.exe`, Claude checks only those that a task needs. Looked up on 2026-12-28: first try **Qwen4-35B-A3B** (Apache 2.0) in a version of about 3 bits, 16 to 23 GB, with llama.cpp through Vulkan, a part of it in RAM (about 100 tokens a second on an RX 9070 XT; the usual 37 GB version is too large here); second gpt-oss-20b (14 GB, just fits on the card). Ollama does not list the RX 9070 for Windows. Nobody has tested either on code from Ghidra. **Not downloaded: ask first, with the exact file.** Order: a trial on functions whose names are in `names.txt`, hidden from it; only when it is wrong no more often than the Haiku agents (about one in five), the 10 000 or so middle and large functions that belong to known objects, in small batches with pauses, because full load on the card once upset the driver. It only reads; answers go into a separate file like `rebase/code/guesses.txt`, all of them unchecked, also those it calls sure

## What helps because the game is 32-bit C++ with Lua (the user's question, 2026-12-31)

What the file itself says: Visual C++ 2008 (linker 9.0), no debug data, always at 0x400000; Lua 5.1.2, zlib 1.2.5, OpenSSL 0.9.8l, Quazal, Wwise, Bink, Direct3D 9. 841 class names are left, all of libraries, none of the game's own.

- [x] **Functions of the game without the game**: `alone.py` (`../code.md`, "The game's functions without the game"). All 4748 recorded answers of `contact.solve` to the last bit; with a copy of the running game's memory also `car.step`, `contact.corner` and `contact.change`, which follow pointers. Left:
  - `check calls` in Rust with made-up inputs beside the recorded ones: our function and the original's on the same thousands of cases
  - The next functions to compare: `car.engine`, the tyre, `contact.change`
- **How the game counts:** its x87 code runs with 24 bits, as Direct3D 9 sets it. With 53 or 64 bits 344 of the 4748 answers differ, by 0.00001 % at most. Driving, collisions and AI use SSE with single numbers beside it. So this explains no distance that is measured today; it matters only for a test to the last bit
- [x] **Which lines of the scripts run when the user does something**: `first_lines` of `dsf-code`, beside `first_calls`
- [x] **What is not the game's is hidden**: `find` counts it, `first_calls` waits for 22 292 functions instead of 35 376
- [x] **DriverSFDecomp read again** with its lists: 28 702 addresses instead of 10 931
- [x] **A picture of the original, drawing by drawing**: `rebase/compare/draws.py` (`../compare.md`), as a list and, without the game, as pictures of a frame or of any step in it. Left: read one frame in the city and compare its order and settings with Original in our engine.
- [x] **Time Travel Debugging**: `travel.py` (`../code.md`). Who wrote `car+0x17c` in one step of the physics: `car.engine+0xae2`, found in a second
- [ ] WinDbg brings an MCP server (`DbgX.Mcp.Proxy.exe`). Not tried; `travel.py` answers the usual questions

Not for us: `reccmp` and the compiler of 2008 (for a copy of the game in C++ that compiles to the same bytes: xob0t does that, we write our own in Rust), RenderDoc (no Direct3D 9), scripts that recover classes from RTTI (the game's own are not in it).

Sources: [apitrace](https://github.com/apitrace/apitrace), [TTD](https://learn.microsoft.com/windows-hardware/drivers/debugger/time-travel-debugging-overview), [WinDbg MCP](https://devblogs.microsoft.com/performance-diagnostics/introducing-windbg-mcp-debug-with-natural-language-grounded-in-evidence), [reccmp](https://github.com/isledecomp/reccmp), [Direct3D 9 and precision](https://learn.microsoft.com/en-us/windows/win32/direct3d9/d3dcreate), [RenderDoc](https://renderdoc.org/docs/getting_started/features.html)

- [~] **ChatGPT's notes about `Driver.exe`** (`message.txt`, 2026-12-31; 308 addresses, 174 of them named here before). Checked against the code: every one of those looked at was right (gears, wheel slots, contacts, table of details). Nothing to repair in the engine came out: the one term we lack, p518 in the change of gears, is 0 in all 150 cars. Five names are in `names.txt`. Worth using later: the table of detail levels 0xF104E8 (10 kinds x 5 levels) for the distances of `picture.md`, the sums of a contact (0xBEFC10, 0xC05F90, 0xBF02E0) for blows between cars, 0x776340 and 0x779960 for how traffic follows. The file is for an executable with another SHA-256 than ours (c79987b0...); the addresses fit
