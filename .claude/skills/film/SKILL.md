---
name: film
description: Makes a film of the ReDSF engine from the choice of a song to the finished file - shots, drives, recording, captions, proof, copies for upload. Use it for "film", "filmik", "trailer", "nagraj", "TikTok", "YouTube", "pod bit", "muzyka do filmu".
---

# A film of the engine

Read `look.md` beside this file first: what the user wants a film to be. State, finished films and songs: `docs/film.md` (search it, do not read it whole) and `docs/tasks/films.md`. Editing in Resolve: the skill `davinci-resolve`. Run commands in the main folder; films lie in `rebase/engine/films`, only on the disk. **Either Resolve or ReDSF, never both** (rule 12): record first, open Resolve after that.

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

## Finishing

0. Play the finished film for the user, unasked, on the TV: `python rebase/film/play_film.py film.mp4` takes the second screen, or the main one when there is no other (user, 2026-12-29).
1. Send the small copy, name the length, the song and what you yourself find weak. Ask for a verdict, not for praise.
2. In `docs/film.md`: the film, its plan, the user's verdict in their own words. A new trap of Resolve goes into `../davinci-resolve/trouble.md`.
3. Broken and unfinished files of your own go to the Recycle Bin. `python tools/dev.py check`. Publishing a film is the user's decision.
