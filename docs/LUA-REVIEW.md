# Lua 5.1 reverse engineering: Astra's questions

**Checked by Claude on 2026-12-28**, on all 1598 scripts and 10 006 functions:

| Question | Answer |
|---|---|
| Several versions of one script | Confirmed: 92 paths in more than one package, 13 of them differ, always in the instructions and not only in names or lines. Among them the two first missions, whose copies in `ScriptsTutorials` are other versions than in `ScriptsChapter1` |
| Does the search hide the second version? | It did. `luaread.py` now shows every version that differs, and `--check` names the package |
| Does the failed function still compile? | Yes, as an empty one: `logic/raceactivitylogic.lua`, line 197 (101 instructions become 1), because the list of instructions is written as remarks. It is counted as a difference, so nothing was hidden |
| The other nine differences | Two have the same instructions or a different order of constants only (`mfeedback.lua`, `tutorial_mission_02_ram.lua`: nothing wrong in the text), the rest are branches the reader does not rebuild (`or`/`and` before a jump, code after a jump). List below |
| Do equal instructions hide other differences? | No: parameters, `...`, upvalues and the nesting agree in every function, and all constants bit by bit |
| Scripts without names and lines | The list of instructions stopped with an error; repaired. The game has no such script |
| Which version does the game load when two packages are active? | **Not checked**: needs a mission started in the game |
| Why does mission 2 stop at `targetstyles.lua:1001`? | **Not checked** |

The questions as Astra asked them:

## New questions from the local script inventory

The local bytecode index contains 1,478 distinct source paths. Of those, 92 occur in more than one package, and 13 of the repeated paths have different bytecode bytes across packages. The text lookup in `luaread.py` sorts packages and then keeps only the first occurrence of each matching path.

| Question | Local evidence and next check |
| --- | --- |
| Which version of a repeated script does the game actually load when both packages are active? | Compare `ScriptsChapter1` and `ScriptsTutorials` for `hud/tutorialmission01boosthud.lua`. Their chunks contain seven and six function prototypes respectively. Trace package activation and use the differing function structure to identify the active copy. |
| Does the lookup hide the exact version behind a compiler mismatch? | Both `hud/tutorialmission01boosthud.lua` and `tutorial_mission_02_ram.lua` are in the mismatch report and have different chunks in those same two packages. The report drops the package name and the lookup suppresses the second copy. Repeat the comparison with package and path retained throughout. |
| Are chapter-specific traffic changes differences in executable script, data constants, or debug metadata? | Both `traffic/trafficeventsdata.lua` and `traffic/trafficspoolingdata.lua` have differing chunks across packages. Compare instruction words, constants, and debug metadata separately, then check when each variant becomes active. |

The local run of `python missions/luaread.py --check` found 9,996 matches out of 10,006 functions and reported one function that the reader could not decompile. A match currently compares instructions and the printed representation of constants. The following questions are hypotheses for independent verification.

| Question | How to check |
| --- | --- |
| Does one failed function produce a Lua file that still compiles because the fallback is emitted as comments? | Find the function whose output contains `-- not decompiled`. Check the status of its enclosing script and compare the function body and prototype count before and after compilation. |
| Do any of the other differences come from how the reader reconstructs short-circuit conditions, loops, or multi-value expressions? | For each location below, compare decoded opcodes, jump destinations, call and return arity, register writes, and closure captures. Record the first difference before assigning a cause. |
| Can the reader produce an annotated listing for every unresolved function, including chunks without source line or upvalue names? | Try a local Lua fixture with debug metadata stripped. Check whether `listing()` can index `p.lines[i]` or `p.ups[b]` safely, and whether instruction offsets and register numbers suffice when names are missing. |
| Can the compiler check distinguish all float32 constants by bit pattern? | Check whether the parser preserves their raw bytes. Test synthetic chunks with positive and negative zero and distinct NaN encodings, then compare the constants using raw bytes as well as `repr`. |
| Can matching instructions and constants hide differences in function metadata? | Compare parameter count, vararg flags, upvalue count, and nested prototype structure separately. Check whether flattening the tree by traversal order can pair the wrong functions when the topology changes. |
| Does the mission harness stop at the second mission’s marker because a native stand-in returns the wrong value or because a prerequisite was never initialized? | Reproduce the stop at `targetstyles.lua:1001`. Record the first unexpected value and trace it back to its producer. Run the existing first-mission controls after changing any stand-in. |

## Locations reported by the local check

| Script | Function start |
| --- | ---: |
| `hud/tutorialmission01boosthud.lua` | 19 |
| `logic/collateraldamagelogic.lua` | 536 |
| `gamelogic/activechallenges/system/mfeedback.lua` | 336 |
| `gamelogic/challengesystem/system/spawnsupport.lua` | 53 |
| `gamelogic/phasemanager/system/phasemanagercore.lua` | 185 |
| `gamelogic/player/localplayer/camerasupport.lua` | 23 |
| `visuals/camera/cameras/intelligentcamera/icaminterface.lua` | 235 |
| `logic/raceactivitylogic.lua` | 197 |
| `logic/tankeronfireactivitylogic.lua` | 462 |
| `tutorial_mission_02_ram.lua` | 0 |

For each location, record the package, function start, first observable difference, and the command or fixture that reproduces it. Mark the cause with `?` until verified. A readable result can be Lua or a listing with labeled branches, operands, and a short description of the unresolved behavior. Keep the original game’s source and bytecode in the ignored `missions/out/` directory.
