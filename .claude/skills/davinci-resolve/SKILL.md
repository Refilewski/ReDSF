---
name: davinci-resolve
description: Edits and renders in the free DaVinci Resolve through our own MCP dsf-resolve - cuts, captions, grades, any footage. Use it for "zmontuj", "montuj", "montaż", "DaVinci", "Resolve", "wyrenderuj", "napisy na film", or when Resolve, its Console or a render does not work.
---

# DaVinci Resolve

A film of the engine begins with the skill `film`. Beside this file: `effects.md` (what a clip can do), `trouble.md` (a message, a refusal, a crash: look there first).

## Before anything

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

## Any other footage

The tool takes it, but no such film has been made yet (2026-12-27).

`cut` takes any files, by whole path: recordings from a phone, OBS, the real game. Read length, size and pictures a second with `ffprobe` first and give `width`, `height`, `fps` of the film to `cut`.

```json
{"project": "Holiday", "timeline": "v1", "width": 1920, "height": 1080, "fps": 60, "music": "C:/music/song.wav", "level": -4,
 "clips": [{"file": "C:/video/a.mp4", "from": 3.2, "to": 7.0, "volume": -14, "title": "First day", "fade_in": 0.5},
           {"file": "C:/video/b.mp4", "from": 0, "to": 2.1, "hit": 0.08, "flash": 0.4},
           {"file": "C:/video/c.mp4", "from": 10, "to": 14, "saturation": 1.08, "fade_out": 1.5}]}
```

For a song that is not from the game: `python rebase/film/song.py song.wav --beats` (16-bit WAV), then let `from` and `to` add up to whole beats. An upright film: `width` 1080, `height` 1920, `zoom` fills the frame.

## Lua through `run`

- Everything starts at `resolve:GetProjectManager():GetCurrentProject()`, methods with a colon. Descriptions: `C:/ProgramData/Blackmagic Design/DaVinci Resolve/Support/Developer/Scripting/README.md`. Names changed in 21: `GetSettings`, `SetProperties`.
- Read first, change after that, and read again: Resolve refuses without a word (`nil`, `false`). While a clip plays or a message is open it refuses more.
- No `io`, no `loadfile`; pictures come out through `look`.
- `ImportMedia` takes a plain list of paths with backslashes. `endFrame` is the frame after the last one. A PNG always gets 5 s: where captions come closer together they have to be films with transparency (`--captions`).
- **Never `comp:Lock()`** in a Fusion composition: the timeline and the render do not show what was changed under it.
- A change that comes back in every film belongs in `resolve_cut.lua`, with a test in `check_resolve.py`.
- In Fusion do not switch off a tool's channels (`ProcessRed` and so on): Resolve 21.2.2 then waits for the frame without end. `ChannelBoolean` does the same work.
- Only our own projects and timelines may be changed or deleted, never the user's.
