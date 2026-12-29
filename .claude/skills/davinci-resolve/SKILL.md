---
name: davinci-resolve
description: How to edit films in the free DaVinci Resolve through our own MCP dsf-resolve, and how to make a film of the engine from the choice of a song to a finished file. Use it when the user says "zmontuj", "montuj", "montaż", "film", "filmik", "trailer", "DaVinci", "Resolve", "wyrenderuj", "napisy na film", "muzyka do filmu", "pod bit", "YouTube", "TikTok", or when Resolve, its Console or a render does not work.
---

# Films in DaVinci Resolve

State, finished films and the user's songs: `docs/film.md`. Here is the order of work and what went wrong before. Run commands in `ROOT` (the main folder, with `docs/TODO.md`); films lie in `rebase/engine/films`, only on the disk.

## 1. Before anything

- **The user does nothing** (2026-12-29): `start` opens Resolve, a new project and the Console by itself in about 15 s, `finish` saves, closes it and plays the film on the TV. Only if `start` fails: any project, Workspace > Console (Lua). Nobody clicks or plays in Resolve while a timeline is being built.
- **Either Resolve or ReDSF, never both** (rule 12 of `AGENTS.md`), also not for a single picture.
- **Never minimise Resolve or push its window off the screen** (tried 2026-12-29): minimised it hides the Console, off the screen it says "Your GPU memory is full" and refuses clips. Behind other windows is fine, `start` puts it there. That message can stay open: OK, `finish` or a restart, a new timeline name.
- **Record first, open Resolve after that.** Resolve left in the background beside long recordings lost the graphics card once.
- `state` tells whether the Console answers, which project and timeline are open. Never ask the user to click something that a tool can do.
- The tools of a new MCP server appear only in a new session. Without them, the same from `rebase/film`: `python -c "import resolve_server as r; print(r.state())"` (`r.cut`, `r.render`, `r.rendering`, `r.ask` for a piece of Lua).

| Tool of `dsf-resolve` | What it does |
|---|---|
| `start`, `finish`, `state` | opens Resolve ready to work; saves, closes and plays a film; project, timeline and every clip on it |
| `cut` | clips in order on a **new** timeline of a project of its own, with grade, zoom, effects, captions, music. The user's open project is saved and left alone |
| `look` | the timeline's picture at up to 6 seconds, with grades and captions. For questions while editing |
| `render`, `rendering` | H.264 into `engine/films`; how far it is |
| `run` | any Lua 5.1; `resolve` is the beginning of the interface |

## 2. A film of the engine

A plan, `rebase/film/plans/<name>.py`, holds shots, cuts and captions; `showcase.py` does the rest. Copy `rebase/film/plans/weather.py` (played by people, `BEATS`) or `rebase/film/plans/fast.py` (a machine, `BPM`). What the words mean: top of `showcase.py`.

| Step | Command (`S` = `python rebase/film/showcase.py <plan>`) | Look for |
|---|---|---|
| 1. song | `python rebase/film/song.py` (list), `… "Go-Go Train" --beats [tempo]` | tempo, `BEATS`, where it gets louder. The program offers related tempos too (3/4, half, double): check the one you take with the strengths it prints |
| 2. drives | `ReDSF.exe --takes [name]` tells where a drive drifts, jumps, and what it touches (`touches: nothing` is what a film needs); `--drive name --wild 1 --at x,z,heading` makes one | action exactly where the shot is |
| 2b. scenes | Shift, boost, instruments, menu, police: `play(…)` in the plan (`rebase/film/plans/news.py`), words at the top of `engine/src/play.rs`; `ReDSF.exe --play x.play --out p --still 1,2,3 --draft` | does it happen, and when |
| 3. stills | `S --stills [shot,shot]` | every beginning and end: is the car there, bright enough, not behind a wall or smoke. It names the shots in which the car hits something |
| 4. record | `S --record [film]`, in the background | only what changed is recorded. A shot added later gets `film="extra"`, or the whole long film is recorded again |
| 5. sound, captions | `S --music`, `S --captions` | both in some seconds, after the recording: what plays backwards (`back=True`) is cut out of it |
| 6. edit | `S --cut "a new name"` | the list it prints: every cut and caption has its place, nothing "refused" |
| 7. render | `render`, then `rendering` | a new file name each time |
| 8. proof | `S --proof <file>.mp4` | **look at the sheets**, every cut. Black, frozen or silent places, loudness (about -14 LUFS) |
| 9. copies | ffmpeg, below | |

**A shot that ends with the car pressed against a wall looks as if it drove in the wall** (the user, 2026-12-27). End it at the hit, or cut away in slow motion. Whether a car really is inside a wall: `check walls FOLDER` of the engine's `check.exe`.

Step 3 is the cheap one: ten candidate places cost some seconds, a recording costs minutes. Do not go on with a shot that is dark or empty there.

```
ffmpeg -v error -y -i F.mp4 -map 0:v -map 0:a -c:v libx264 -preset fast -crf 17 -pix_fmt yuv420p -c:a copy -movflags +faststart F-upload.mp4
ffmpeg -v error -y -i F.mp4 -map 0:v -map 0:a -vf scale=1280:-2 -c:v libx264 -preset fast -b:v 2100k -maxrate 3000k -bufsize 6000k -pix_fmt yuv420p -c:a aac -b:a 128k -movflags +faststart F-small.mp4
```

The small one goes to the user with SendUserFile.

## 3. Any other footage

The tool takes it, but no such film has been made yet (2026-12-27).

`cut` takes any files, by whole path: recordings from a phone, OBS, the real game. Read length, size and pictures a second with `ffprobe` first and give `width`, `height`, `fps` of the film to `cut`.

```json
{"project": "Holiday", "timeline": "v1", "width": 1920, "height": 1080, "fps": 60, "music": "C:/music/song.wav", "level": -4,
 "clips": [{"file": "C:/video/a.mp4", "from": 3.2, "to": 7.0, "volume": -14, "title": "First day", "fade_in": 0.5},
           {"file": "C:/video/b.mp4", "from": 0, "to": 2.1, "hit": 0.08, "flash": 0.4},
           {"file": "C:/video/c.mp4", "from": 10, "to": 14, "saturation": 1.08, "fade_out": 1.5}]}
```

For a song that is not from the game: `python rebase/film/song.py song.wav --beats` (16-bit WAV), then let `from` and `to` add up to whole beats. An upright film: `width` 1080, `height` 1920, `zoom` fills the frame.

## 4. How it should look

- **Calm** (user, 2026-12-27, after a wild edit of 147 cuts): no fast changes, slow comparisons (one line over the picture in 7 s), nothing played backwards. Start from `rebase/film/plans/calm.py`. The wild effects only when the user asks for them.
- **The car hits nothing** (user, 2026-12-27): no other car, no wall, and it does not head for one. It drives nicely and drifts. The driver of `--drive` (`engine/src/pilot.rs`) sees to it; `--stills` names shots with a blow.
- **Everything drawn is in the style of Driver: San Francisco, as so far** (user, 2026-12-29): captions, signs, icons, cards, thumbnails and transitions come from `captions.py` (slanted gold letters, our logo) and follow the game's own interface; no other fonts, colours or ready-made templates. The mood is Driver's: warm, hazy light, San Francisco, handsome cars, funk, soul and blues of the game's soundtrack.
- **Show the whole engine, not only the news** (user, 2026-12-29, about the first TikTok film of 0.1.3: "kiepski", not all the new things in it): people should see what they install and what it can already do. Varied cars, places, weather, light and cameras; no two similar shots in a row.
- **Made to reach many people** (user, 2026-12-29): the strongest moving picture and a true hook in the first second, on TikTok recorded upright, short shots, an end that leads into the beginning. Captions away from the edges, where TikTok has its buttons.
- **Frames blended from 120 a second** (user, 2026-12-29: "remember it"), in every shot: `FPS = 120` and `--finish`; it leaves out scenes of `play(…)`, those have to be blended separately.
- **The final edit is made in DaVinci Resolve** (user, 2026-12-29), not put together with ffmpeg alone.

What the user said counts more than this list.

- **Dynamic:** cuts on the beat, 4, 2, 1 and half a beat long; quiet parts of the song get long shots and the logo, the loudest part the fastest cuts. Start with a picture, not with a title.
- **Our logo and icons** (`captions.py`), never plain text titles. A caption says what is seen under it, in at most four words, and stays at least one beat.
- **Original beside Modern** in different ways: the same moment by turns on each beat, and a slanted line that moves. DLSS 5 on and off shows almost nothing in motion: do not compare it.
- **Honest:** night, rain, storm and snow in Original are ours, the picture says so and never sets them against the game. Nothing in a caption that the program cannot do.
- `hit` 0.05 to 0.08 on every cut, `flash` 0.4 to 1 only where a part begins, `tremble` rarely. **On snow and bright sky `flash` at most 0.2 to 0.3:** more burns the picture white.
- **"Insane" when the user asks for it:** see below. Otherwise one or two such places in a film are enough.
- Drives in motion: a drift seen from a standing camera, a wheel, a drone; not three shots in a row from the same camera.
- A song of the game: the user wants them. Say once that YouTube and TikTok may mark or mute it. Songs and films never go to the repository.

Effects of a clip in `cut` (and in a plan). All are over within a quarter of a second, a clip shorter than that gets them faster:

| Field | What is seen |
|---|---|
| `hit`, `pump` | the zoom jumps on the cut; and again at the given seconds (in a plan: beats) |
| `spin` 15 to 40, `whip`, `leave` -1 to 1 | comes in turned; is thrown in, or out, sideways. Blurred, the edges are reflections. `leave` and the next clip's `whip` with the same sign make one movement |
| `split` 0 to 2, `negative` seconds, `flash`, `tremble` | red and blue apart; inverted colours (0.034 = two pictures); white light; shaking |
| in a plan only: `back`, `pace` of a shot | backwards; slow motion, 0.06 = time stands still while the camera goes round |

`rebase/film/plans/weather.py` shows what a wild edit is made of: time stopped in a drift, the same quarter of a beat four times, one drift that goes on while weather and style change every half beat, a bar of quarter beats at the end. Same effect twice in a row looks like a fault: take them by turns.

## 5. Lua through `run`

- Everything starts at `resolve:GetProjectManager():GetCurrentProject()`, methods with a colon. Descriptions: `C:/ProgramData/Blackmagic Design/DaVinci Resolve/Support/Developer/Scripting/README.md`. Names changed in 21: `GetSettings`, `SetProperties`.
- Read first, change after that, and read again: Resolve refuses without a word (`nil`, `false`). While a clip plays or a message is open it refuses more.
- No `io`, no `loadfile`; pictures come out through `look`.
- `ImportMedia` takes a plain list of paths with backslashes. `endFrame` is the frame after the last one. A PNG always gets 5 s: where captions come closer together they have to be films with transparency (`--captions`).
- **Never `comp:Lock()`** in a Fusion composition: the timeline and the render do not show what was changed under it.
- A change that comes back in every film belongs in `resolve_cut.lua`, with a test in `check_resolve.py`.
- In Fusion do not switch off a tool's channels (`ProcessRed` and so on): Resolve 21.2.2 then waits for the frame without end. `ChannelBoolean` does the same work.
- Only our own projects and timelines may be changed or deleted, never the user's.

## 6. When it breaks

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

## 7. Finishing

0. Play the finished film for the user, unasked, on the TV: `python rebase/film/play_film.py film.mp4` takes the second screen, or the main one when there is no other (user, 2026-12-29).
1. Send the small copy, name the length, the song and what you yourself find weak. Ask for a verdict, not for praise.
2. In `docs/film.md`: the film, its plan, the user's verdict in their own words. A new trap goes into the table above.
3. Broken and unfinished files of your own go to the Recycle Bin. `python tools/dev.py check`. Publishing a film is the user's decision.
