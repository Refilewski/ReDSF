# Driver.exe traffic functions: Astra's findings, checked

Found by Astra with Ghidra, **checked by Claude on 2026-12-28** in the code, on the city file and in the memory of the running game. The names in `code/names.txt` have lost their question marks. The layout of lanes is in `FORMATS.md`, "How a lane leads on".

| Question | Answer |
|---|---|
| Counts on the file (1695 roads, 4511 segments, 8014 edges, 4199 direct links, 3815 crossings) | all confirmed, to the last one; every way over a crossing also leads to a road that is joined to that end |
| Why do the crossing flags stand at different places? | The game rewrites the records while loading: bits 0 and 1 of the file's byte +0x13 are the word +0x0E in memory, for all 3815 records. +0x10 gets a number worked out by the game (its meaning was not looked up) |
| Which direction is bit zero? | 0 along the road, 1 against it |
| Are roads removed before others are added? | Yes: first a pass that only removes, then the cursors go back and a pass adds. Normally one step a call; a forced update may do a million, so both passes end in one call |
| Can the two lists hold the same roads in another order? | No, both are sorted by the same key. In the game: 46 roads, the same and sorted in both |
| The flag of `0x774030` | One way or divided, as Astra thought: 6 of 46 active directions had it. It stands at +0x27F4 of the direction and goes to `traffic.replan` |
| Are the links between lanes mutual? | Yes, 194 of 194 in the running game. **But they are not neighbours side by side:** +0x768 is the lane before, +0x76C the lane after, on other roads. The names were changed to `linkRoadsEndToEnd` and `unlinkRoadsEndToEnd` |
| Which Lua functions reset the traffic? | On and off, `ResetTrafficSystem`, both of the model override, a change of settings, and stopped or abandoned when the state changes. `clearStoppedTrafficLaneTrackExclusions` does not |
| The other list of lanes (`0x772240`) | Filled by `0x76EFC0` and emptied by `0x76F220`, at most 144 lanes, each with the lanes before and after it. Who uses it is known only by its class (`C_e347a0`), so these two names keep their question mark |

Of use for the engine: its own traffic chooses ways by the ends of roads; with these links a car would take the lane the makers meant.

The questions as Astra asked them:

## Resume here

**Why do the crossing flags appear at different offsets in memory and on disk?** Start with `0x76F570`, `0x772800` and the loader of AIEX table `0x98`. Ghidra shows reads of a word at crossing record +0x0E. Its low bits agree with the source and destination directions only 1,898 and 1,879 times out of 3,815 respectively, using the inverted source bit. On disk, byte **+0x13** has the exact correspondence for all 3,815 records. Check for a conversion during loading or a different runtime layout before assigning names to those flags.

## Checks on san_franciscoAI.fchunk

Read AIRT / NONR / AIEX using the directory pairs in `FORMATS.md`. These counts refer to the local file.

- **Which direction is bit zero?** In all 1,695 roads, bytes +0x22 and +0x23 match the counts of lane types 1 and 2 respectively in every segment (4,511 segments). The 58 roads with unequal counts distinguish the two orders. The existing lane descriptions identify 1 as along the road and 2 as against. The direction selectors are therefore 0 along and 1 against. Check `0x7723A0` and `0x907030`.
- **Can an edge belong to more than one direction?** For direction 0 or 1, read the first edge index at road +0x0C or +0x0E and the count at +0x22 or +0x23. The ranges cover each of the 8,014 entries in table 0x88 exactly once (4,036 along, 3,978 against). Every edge's parent at +4 matches the owning road.
- **Where does a lane lead?** For each edge the pair (byte +0x10 masked with 0x7F, byte +0x11) is either (1,0) for 4,199 direct links or (0,1) for 3,815 crossing links. In table 0x90 the low 15 bits select the destination edge and the high bit agrees with its direction in all 4,199 cases. In table 0x98 the source and destination indices are at +0x14 and +0x16. The source matches the referring edge in all 3,815 cases. Every destination is consistent with the appropriate road-end connection in table 0xC0 or 0xC8.

## Other checks for Claude

- **Does the update remove roads before adding them?** In `0x770A50`, the low byte returned by `0x76F770` sets both +0x503644 and +0x503645. The latter blocks additions until the cursors rewind. Check whether a forced update completes both passes in one call.
- **What is the exact meaning of the flag from `0x774030`?** It tests empty directions or separated groups of driving lanes. Trace the byte at active direction +0x27F4 to consumers before accepting the tentative name.
- **Are the neighbour links reciprocal?** Follow `0x76F570` and `0x76EF00`. Lane +0x768 and +0x76C hold neighbouring road-direction objects, +0x770 and +0x771 their lane indices. Lane stride is 0x7FC. Distinguish the list node from its payload eight bytes later.
- **Which Lua actions reset traffic?** Check `0x64D080`, `0x64D0E0`, `0x64D180`, `0x64D390`, `0x64D8F0`, `0x64D920` and `0x64D970` against the internal functions in the provisional block. The stopped-traffic exclusion list cleared by `0x64D340` at +0x5CA858 is separate from the lookup in `0x772240`. Follow `0x76EFC0` and `0x76F220` to identify the latter.

## Original questions

| Address | Proposed name | Evidence and question for review |
| --- | --- | --- |
| `0x771690` | `traffic.encodeRoadKey`? | Converts a pointer to a record index using stride `0x34`, doubles the index, and adds the second field. `traffic.step` compares the result for wanted and active road entries before deciding which to add or remove. Does the second field represent road direction or another binary variant? |
| `0x771740` | `traffic.decodeRoadKey`? | Uses the upper bits to recover the record pointer and stores bit zero in the second field. `traffic.step` calls this after encoding and checks both recovered fields against the inputs. Which road record type owns this key? |
| `0x76F770` | `traffic.wantedRoadsDifferFromActive`? | Walks the wanted array at `this+0x50182C` and the active linked list rooted at `this+0x501810`. It returns true in the low byte when their keys differ at the same position or when one sequence ends before the other. Does `traffic.step` use the low byte exclusively, and can these sequences ever contain the same roads in a different order? |

Use Ghidra MCP `get_functions` with `decompiled_code,callers,callees` for each address and `0x770A50` (`traffic.step`). Remove each question mark in `names.txt` only after independently checking the name.
