# When Resolve breaks

| What is seen | Why, what to do |
|---|---|
| "the Console took the line, but Enter did nothing", "the helper … ended" | a message window is open in Resolve, usually after a failed render. The user clicks OK; do not click for them |
| "Timeout when waiting for frame N … frame dropped" | the file under frame N was written again with another length: Resolve remembers the old one. **Never write over a file that Resolve has:** a new name (captions carry film and length in the name, music a number made from the edit), then a new timeline. Proven on 2026-12-27: the same edit with new files rendered to its end |
| "no picture" from `look`, `Failed to <Read record frame …>` in the log every 10 s | an effect at that frame never gets ready. Try the clip's effects one by one on a small timeline of our own, half a second a frame is normal |
| "the Console of Resolve is closed" | Workspace > Console, with a project open |
| "did not answer in N s" | Resolve is busy, shows a question, or the Console stands on Python |
| "there is a timeline … already", "there is … .mp4 already" | a new name. An mp4 of a failed render stays locked until Resolve closes |
| "Your GPU memory is full" with memory free, clips refused | Resolve lost the graphics card (`CL_INVALID_CONTEXT` in `ResolveDebug.txt`). Only a new start of Resolve helps |
| Resolve is gone, a `.dmp` in its folder of logs | it crashed. `start`, then the user opens a project and the Console. The unfinished timeline: take another name. A `Resolve.exe` without a window may stay behind; ask before ending it |
| `refused: VideoQuality` | always so, harmless: about 110 to 140 Mbit/s come out, hence the copies |
| nothing works any more | `S --paste "name"` puts the edit on the clipboard; the user pastes it into the Console and presses Enter |

Resolve's own log: `%APPDATA%\Blackmagic Design\DaVinci Resolve\Support\logs\davinci_resolve.log`. Tests: `python rebase/test.py film`; with the real one, changing nothing: `python rebase/film/check_resolve.py live`.

**No other way in:** the free version runs no scripts from outside since 21.1. Do not put anything into Resolve's process and do not install other people's MCP servers for it; four were read on 2026-12-27 (`docs/film.md`).
