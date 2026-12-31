# Films: replays, a film editor, recording, MCP

Written 2026-12-27 at the user's wish: cinematics, highlights, edits and showcases for YouTube and TikTok, with the Original on the left and Modern on the right of a slanted, moving line, and with weather, hour and effects that change during the film. **Not judged by the user yet.**

| Piece | Where |
|---|---|
| Take: a drive that was kept, 60 beats a second (car, damage, traffic, people, hits) | `engine/src/take.rs` |
| Film: a text file with shots, cameras, paces, changes, the line between two styles | `engine/src/film.rs` (the whole format is described at its top) |
| Scene: the game played after a script and recorded with instruments, Shift, menu and sounds (`--play`, 2026-12-28). A take knows nothing of these; a scene can also keep its drive as one (`keep NAME`) | `engine/src/play.rs` (all words at its top) |
| Actors: other cars, parked cars, people, and what they do at which second | `engine/src/cast.rs` (all words at its top, only the thinking), `engine/src/troupe.rs` (in the game) |
| The game's own cutscenes: cameras, cars, curves, shaking (read from the player's copy) | `engine/src/cutscene.rs` (only the thinking), `engine/src/troupe.rs` (`scene`, `ridden`) |
| Recipes: how a drive is made, so that a film is a whole scene in one file | `engine/src/recipe.rs`; examples `rebase/sdk/films`, for players: `SDK.md`, "A film" |
| Editor in the program, drawing, sound, `--film` and the other commands | `engine/src/studio.rs`, its pages in `menu.rs` |
| MCP `dsf-film` and its test | `mcp_server.py`, `check_mcp.py` (also in `test.py film`) |
| Films that show the engine: the tool, a plan for each film (shots, cuts on the beat, effects), the pictures over it (logo, icon, gold signs and words), a song of the game | `showcase.py`, `plans/`, `captions.py`, `song.py` |
| Editing in DaVinci Resolve through its Console: MCP `dsf-resolve` | `resolve_server.py`, `resolve_console.ps1`, `resolve_cut.lua`. Test: `check_resolve.py` with `fake_resolve.lua` |

Everything made lies in `engine/films` (only on the disk): `takes/*.take`, `*.film`, `*.mp4`. `ffmpeg` has to be on the PATH.

## In the program

The menu (Esc) keeps the last minute of driving and opens the editor. The first film is cut by itself from the best moments: crash, jump, drift, near miss, speed.

| Key | In the editor |
|---|---|
| Space; left, right; , and . | play; time; one picture |
| up, down; 1-9, 0; X; Del | shot; its camera; cut in two; take out |
| I, O; [, ] | later beginning, earlier end; slow in the middle, as it was |
| V, then K | own camera: fly, and put points that it goes through |
| L, K, F2-F9 | hour, weather, style and effects **from this second on**; at second 0 for the whole film |
| Enter; Z; Esc; J | record; undo; all settings; back to driving |

**Cars and people** (Esc, 2026-12-29, night; `crew.rs`): *Who* goes through the car of the drive and everybody else in the film. *One more*: a parked car, somebody on foot, or a car that drives behind (the program makes that drive, then the film opens again). Each can be moved beside the car of the drive in steps of 0.25 m and 15 degrees, or put where the picture looks (V: own camera), and the camera of the shot can follow. *At ... s of the drive*: doors, indicators, siren, brake lights, horn; for people walking to where the picture looks (again at the same second: one more point), turning, an animation. *What happens* lists it all: left and right earlier or later, Enter takes it out. Green marks on the line of time are these cues. Somebody who cannot be there (no ground) is not added, and the line says why.
**Cutscenes of the game** (in the same menu): opens one of the 88 as a film of its own, `scene-NUMBER-NAME.film`.

In the menu besides: how a change comes (at once, slowly, along a slanted line) and how long it takes; compare with Original or Console and seven kinds of the line; formats 16:9 up to 4K, 9:16, 1:1, 21:9; 24, 30 or 60 pictures; automatic films of 10 to 60 s. Every change is saved at once. Leaving gives back the car, the place and the user's own settings.

## Good to know

- Recording runs as a second process and is not real time: every picture is drawn whole, with DLSS 5. Measured 2026-12-27: 19.7 s of 1080p60 in 75 s, 12 s of 1080x1920 with two styles in 76 s.
- **The best drives and their places**: `film-drives.md`, written by `python rebase/film/drives.py` (the user's wish, 2026-12-29).
- **Where the time goes** (2026-12-29, Radeon RX 9070, 3 s of 1920 x 1080, one run each): `DSF_TIMES=1` with `--film` or `--play` writes the milliseconds a picture at the end. Copying the picture out of the card's buffer took 29 ms, because the buffer lay in memory the processor reads slowly; `Buffer::back` asks for cached memory (0.8 to 1.3 ms now). The whole recording, loading included: `quality=best` 12 s -> 5 s, the same with `blend 2` 21 -> 8, `quality=high` 10 -> 3. At `high` the film is the same to the last pixel. At `best` two runs of the same program differ by themselves (43 dB), old against new 40 dB; one picture looked at, no difference seen. Not measured: 4K, two styles, `--play`, other cards.
- **Film quality** (2026-12-29, not judged): `quality=film` in the style with `fps 24`, `samples 16`, `shutter 180`, in a `.film` or `.play`. The engine draws so many moments while the shutter is open and adds them up in linear light, so wheels, shadows, edges and noise come out as from a camera. `samples` goes up to 256; 16 leave faint stripes on things that rush past close by, 32 hardly any. `quality=film` alone means: DLSS 5 as in `best`, scale 1, light that bounces 8 times instead of 3, the city in full detail to 1800 m instead of 900.
  - `--out x.mp4` is then H.265 with 10 bits, `--out x.mov` always ProRes 422 HQ, a master for editing (not tried in Resolve). With `samples` the 10 bits are real: 739 levels of grey in a picture against 190. Films with two styles or changes of the settings go through working copies of 8 bits.
  - Measured on the RX 9070, 1 s at 24 pictures: 1080p 8 s with 16 samples, 14 s with 32 (`best`: 2 s). 4K with 16 samples: half a second in 13 s, about a second a picture.
  - The bounces and the distance alone change little: 51 dB against `detail=3` in one scene on the bridge, for the same time. Other places not measured.
- **The film camera** (2026-12-29, not judged), in any `shot`; the words are at the top of `film.rs`:
  - `lens=35,85` in mm (24 mm high picture) instead of `fov`; `stop=2.8` is the aperture, the blur follows the formula of a thin lens; `focus=car,12,car` rests at each and is pulled to the next. In every style, also Original.
  - `roll`, `slide` (metres along the road), `hand=1`, `ease=1`, `hold=1` (dolly zoom). New cameras: `rail`, `lift`, `hand` by the road; `door`, `hub`, `driver` fixed to the car.
  - Measured: from 4 to 14 m in a dolly zoom the car's width goes from 342 to 312 of 640 pixels. 5.5 s at 1080p24, `quality=high`, 8 samples, blur on: 13 s. No jumps between pictures except at cuts, in two films on the bridge.
  - The blur looks through no glass: what is behind a window gets the sharpness of the window's depth, if the window writes one (not looked into). Largest circle: 5 % of the height as radius.
- **Actors** (2026-12-29, not judged): lines `actor` and `cue` in a `.film`; the words are at the top of `cast.rs`, `ReDSF.exe --cast` lists cars, people and animations (about 60 for each of the two skeletons).
  - **A chase**: `--drive a`, then `--drive b --with a --car 271`, then `--drive c --with a,b --gap 26`. Each new car drives after the first one through the same traffic and knows where everybody will be, because it is written in the take. In the film: `take a`, `actor cop take=b`, `cue 0 cop siren on`, and `on=cop` in a shot for a camera that follows the police. Tried from two places: 7 to 29 m behind; from one of them all three cars touched others, from the other only the last one touched a wall as it started.
  - Actors have the wheels, springs, dents, smoke, marks and sound of a car that is driven. The traffic of the take does not see them: two drives made apart from each other may go through one another.
  - **Doors**: the hinges are the game's (point and axis in its files, in every door looked at; its own limit is 0, so there no door opens), how far they open is ours. Looked at: Challenger, DeLorean (upwards), police Charger with the rear door. Panels without a hinge stay shut, for example the rear doors of car 271.
  - Seconds of a cue are those of the take, not of the film. People walk straight from point to point, also through walls. Actors are not in shots with a `take` of their own.
  - Example: `act-demo.film` (14.3 s, 1080p60 at `best`, recorded in 18 s). The 17 pictures of `shots.py` stayed the same.
- **The game's cutscenes** (2026-12-29): `take scene:66` in a `.film`; `--scenes` lists all 88, `--scenes 66` the cameras and cars of one. No line `shot`: the whole scene, one shot for each camera. The other cars are actors called `car9` (the number of the track), so `on=`, `cue`, styles, `against`, slow motion and every other camera work with them. A shot with `cam=game` over several cameras is cut by itself.
  - In mode 0 a car is led along the places of the scene; wheels, springs, slip and smoke come from our own driving model with the pedals, steering and gears of the scene (`Scene::drive`). A car that is not there lies 500 m under the city.
  - **Checked by numbers** on scene 66: 14 cars, their place is the road under the car (the middle one 6 mm off), wheels touch 99 to 100 % of the time, top speed 148 km/h, and engine speed by road speed gives the ratios of our gears (3rd gear: 175 against 171, 145 against 144). All 88 scenes are read to the end. Recorded and looked at: scene 66 (`films/scene66.mp4`, 27.5 s at `best`); stills of 36, 60 and 74.
  - **The camera, measured beside the running game** (2026-12-29, `compare/scenes.py`, game's own `Cutscene.GetMatrix` some 120 times a second, 11 scenes: 36, 39, 60, 61, 65, 66, 69, 70, 71, 74, 79): where it does not depend on a car that drives behind points, the place agrees to 0 to 8 cm in the middle of each shot (worst 0.24 m) and the direction to 0.002 to 0.03 degrees. The clock of the game's script is 6 to 8 ms off the picture. The angle of view is not measured.
  - Found and repaired by it: a camera that looks at another camera (14 scenes, 7 % of all camera time) or at a person looked up to 174 degrees past it; now 0.002.
  - **Cars that drive by themselves** (modes 1 to 3; 4 % of camera time hangs on or looks at one, 23 scenes) drive with their own physics since 2026-12-29, behind the points of their way like in the game (`engine/src/follow.rs`; `FORMATS.md`, "Cutscenes"). Measured by the cameras on them, middle of the shot, before and now: scene 66 (21.4 s) 3.47 and 1.10 m, 2.26 and 0.07 degrees; scene 65 (6.3 s) 19.5 and 0.12 m (worst 34.4 and 0.40); scene 60 (7.6 s) 0.36 and 0.10 m, 4.1 and 0.12 degrees, (11.7 s) 0.68 and 0.18 m, 2.4 and 0.24 degrees.
  - Not alike yet: scene 39 from 4.7 s. The game's truck (number 201) comes to a stop, ours follows its way, so the camera that looks at it turns away (up to 99 degrees). Why is open. Not another car: it is the only one of the scene. Not the data either (read 2026-12-29): mode 2 and full gas all the time, no brake, a way that goes on at 7.2 m/s. Near the way a barrier or something as long (prop 22, half length 12 m) turns by 80 degrees between 2.8 and 5.4 s; that the truck touches it is a guess. The truck's track has no events of its own that could stop it: its channels 19 and 20 are empty (2026-12-29). To be measured in the running game: speed and place of the truck from 4 to 6 s. Mode 3 (only pedals) is written, no recorded scene shows it to a camera.
  - **People** (2026-12-29, night): drivers, passengers and people on foot with the animations of the scene (`people.rs`, `story`; `troupe.rs`, `hire` and `posed`). Looked at: scenes 11, 65, 66, 71, 79. In 2, 25 and 35 the inside of the car is too dark to see anybody. Birds are missing, and before its first clip nobody on foot is drawn.
  - **The game's films over the scenes** (2026-12-29, `reel.rs`): 46 scenes show their Bink film over our picture, read by `ffmpeg` from the player's own copy, with its music and the voices of the game's language. Only with `cam=game`; `movies 0` in the `.film`, or the switch in the editor, leaves them out. In an upright film it stays 16:9.
    - Measured on scene 14: 7 of 7 pictures of a recording and the still show the right picture of the film; the sound is 5 ms early. The place looked for is a quarter of a picture before the wanted one: with half, `ffmpeg` sometimes gave the one before (48 films, 5 places each, none wrong now).
    - Looked at: scenes 2, 4, 12, 14, 27 and 14 upright. In 12 the city is seen when the film has ended.
    - Not measured yet: the same beside the running game (colours, whether the film gets the game's effects, what is seen after its end, how loud the city is meanwhile). The editor shows the film but does not play its sound; the switch was not tried in the window.
  - Props: 376 of 377 are there (`Set` in `props.rs`, `furnish` in `city.rs`), with the models of the player's own city; which model stands in the player's `Driver.exe`. 17 break: when and with which speed is the scene's, how the pieces fly is ours, as in the city. Everything follows from the second of the scene, so winding back gives the same (tested on all 46 scenes). 286 of 369 with ground under them stand within 10 cm of it, the rest hang, lie on others or are barriers. Looked at 2026-12-29: scenes 3, 9, 27, 34, 45, 64 in stills, 3 and 9 also recorded; not compared with the running game. Missing: cars do not bump into them, and what a scene breaks stays out of the city's own things.
  - The 5 camera changes that blend are in it since 2026-12-29; a film is not cut there. Tested on all five: no jump, begins with the first camera and ends with the second. Looked at: scene 7.
  - Ravens (2026-12-29): 50 in 12 scenes, `Graph` in `moves.rs`, `bird` in `people.rs`. They sit, look about by lot, land with the clips of the scene and fly off when it says so (38 of 50). The lots are ours and the same every time. Looked at: scenes 3, 4, 5, 6 and 70, on the edges of the billboards; not compared with the running game. Their croaking is missing (sounds of the scenes).
  - People of the street go back to ordinary standing after their clip; those of the story keep its last pose, and before their first clip stand in its first (a guess: the game names a graph for them that is not in the file).
  - Missing: moods, coloured effects, sounds of the scenes besides those of the films, blows and dents.
- **A scene in one file** (2026-12-29, not judged): lines `drive` in a `.film`. `--film`, `--still`, `dsf-film` and the editor make the drives that are missing, each in a process of its own; `--film x --make` makes only them.
  - Beside every take made by the program lies `NAME.recipe` with its line. A take with the same name and another recipe, or none, is never written over: the film is refused with a message. When a lead is made anew, those that follow it are too.
  - The same recipe gave the same take byte for byte (12 s, tried once).
  - `by=second,left,ahead,turn` puts parked cars and people beside the car of the take; `cast.rs`, `settle`. Nobody looks whether a wall is there.
  - Time: an example with one drive 14 to 16 s until the small pictures are ready, `chase` with three drives 31 to 35 s.
  - The examples stand on the bridge and in the hills; the first tries downtown were too dark at golden hour and the cars touched walls. On the bridge a drive begins between the lanes and touches posts in the first seconds, so the shots begin later (`touches` in `--takes` calls posts "a car", 800 N s each).
- **Blended pictures** (2026-12-29): `fps 120` and `blend 2` in a `.film` or `.play` make a film of 60, each picture of three with weights 1 2 1, in linear light, never over a cut. `blend N` goes up to 8.
- A slow change of only the hour in Modern moves the sun. Everything else is drawn as two films laid over each other. The left style follows only hour, weather and mood.
- **The engine never records the game's songs** (a copyright claim on YouTube and TikTok). A film may have the user's own: `music C:/song.mp3 0.8`. `apart 1` also writes left and right separately, for an editing program. The user wanted a song of the game in the second showcase (2026-12-27): `song.py` takes it out of the user's copy, only on the disk; before it is put on YouTube or TikTok, expect a claim.
- An upright film sets its cameras farther away, so that the car fits.
- **The driver of `--drive`** (`engine/src/pilot.rs`): ten times a second it drives the next 2.9 s in its head in about 150 ways, with a copy of the car, the game's own physics, the real ground and the traffic as it will be by then (`Traffic::foretell`), and takes the best: metres made and time sideways in bends count, walls, cars, pavements and spins cost. `--wild 0` calm to `1` sideways round the corners. The last 21 drives from 12 places (14 to 16 s each, 60 cars in the streets) touched nothing. It uses all cores for about half as long as the drive. Weak: it turns seldom, 4 corners in 9 drives, 2 of them sideways.
- **A scene**: `ReDSF.exe --play x.play --out x.mp4`, `--still 1,4.5 --draft` for pictures in some seconds. In a plan: `play(name, text, begin)`, cut like a shot. It is the same every time only as long as nothing before it changes: another number of cars is another street. A ramp truck: `behind 24 28 truck` and `aim 1`, on a road without a crossing.
- Without the window: `ReDSF.exe --film a.film --out a.mp4 [--from 2 --to 5] [--draft]`, `--still 1,2.5`, `--check a.film`, `--takes [name]`, `--drive name --seconds 40 --wild 0.5`, `--direct take --out a.film`.

## DaVinci Resolve

**How to make a film, step by step, the tools, the taste of the user, what to do when it breaks: the skills `film` and `davinci-resolve`** (`../.claude/skills/`). Here is only what was made and found out.

**Songs of the next films, in this order** (the user, 2026-12-28; all are in the game's files, `song.py` lists them): 1. ~~Dr. John, "(Everybody Wanna Get Rich) Rite Away"~~ (used 2026-12-29); 2. Maps, "Let Go Of The Fear"; 3. Narco, "Worth It"; 4. The Dirtbombs, "Chains Of Love"; 5. The Heavy, "Big Bad Wolf"; 6. The Heavy, "How You Like Me Now"; 7. Heavy Trash, "Good Man"; 8. The Herbaliser, "On Your Knees". Cross out what is used.

Films made this way, 2560 x 1080 at 60 (`-upload` was a lighter copy, `-small` one for a phone). **All recordings went to the Recycle Bin on 2026-12-28 at the user's word**; the drives (`takes/`), `*.film`, `*.play` and the plans stayed, so a film can be drawn again:
- **`ReDSF-013-tiktok-2.mp4`** (2026-12-29, 58 s, 33 shots, upright): the whole engine as it is, after the user called the first TikTok film "kiepski": city, looks, weather, cars, driving, ram, damage, Shift, traffic, police, interface, "No missions yet". All at `quality=best`, blended from 120 a second by the engine; plan `plans/tiktok_full_best.py`, text `ReDSF-013-tiktok-2-text.txt`, Resolve project "ReDSF 0.1.3 Portrait Showcase". Not judged yet.
- **`ReDSF-013-youtube.mp4`** (61 s, 1920 x 1080) and **`ReDSF-013-tiktok.mp4`** (24 s, recorded upright, 1080 x 1920; in the Recycle Bin since 2026-12-29 at the user's word, `ReDSF-013-tiktok-2.mp4` replaces it), 2026-12-29: made by ChatGPT (`codex exec`, gpt-6.2-sol) with `dsf-film` and `dsf-resolve` after an assignment and corrections from Claude; plans `plans/redsf013.py` and `redsf013_revision.py`, texts `ReDSF-013-texts.txt`, Resolve project "ReDSF 0.1.3 Films", recordings in `films/tmp-013`. Dr. John, "Rite Away". The user wanted reach: a hook in the first second, a loop on TikTok. Not judged yet, not published. Weak: bonnet and bumper camera one after the other on TikTok look alike; ram is not shown.
- **`ReDSF-news-2.mp4`** (2026-12-28, 71 s, 13 cuts; the user: "zajebisty film", and puts it on YouTube without us, link to come): `plans/news.py`, the new things of 0.1.2 played by the program (`--play`) with instruments and sounds: boost, ram, props, hydrant, ramp truck, Shift, police, map, menu; Big Joe Louis, "Go-Go Train" from its beginning. Found on the way: Shift burns out by day (golden hour or night is right), headlights at night hide cars seen from the front, police cars get into the chase camera.
- `ReDSF-showcase.mp4` (2026-12-27, 90 s, 21 calm shots, our own music). The user: "zajebiste", but wanted music from Driver, features and more pace. Its plan was replaced by the next one; the timeline is still in Resolve.
- `ReDSF-fast.mp4` (2026-12-27, 67 s, 74 cuts): DJ Shadow, "100 Metre Dash", from 97.5 s to its end; what the engine can do in gold words; Original beside Modern five times. Plan: `plans/fast.py`; what to run is at the top of `showcase.py`.
- `ReDSF-weather-3.mp4` (2026-12-27, 61 s, 51 cuts): night, rain, storm and snow in Original too, to Big Joe Louis, "Go-Go Train". The user: one shot "drives in a wall" (`snow2`: after a crash the car stands pressed against a shop front), and asked for some insane editing.
- `ReDSF-showcase-4.mp4`, `plans/calm.py`: calm, as the user asked (not judged yet): 13 cuts in 73 s, each weather first in Original, then one line that goes slowly over the picture to Modern; Sugarman 3, "Funky So And So". Its successor, **`ReDSF-showcase-6.mp4`** (91 s, 17 cuts; the user put it on YouTube on 2026-12-27: https://youtu.be/LpmWz4ZcPQc, linked in the main README with `compare/images/film.jpg`): the same with a Ford GT, a RUF, a Countach and a Zonda in Modern, frames blended from 120 a second and one look for all recordings (`showcase.py calm --finish`). `-5` is the same with greys that turn green: `eq` of ffmpeg cuts off fractions of a colour.
- `ReDSF-showcase-2.mp4`, `plans/weather.py` (the user: too fast, the pieces played backwards are horrible): the same song and theme, 147 cuts, a wild edit in which the car hits nothing: time stopped in two drifts, one drift that goes on while weather and style change every half beat, stutters, pieces played backwards. `ReDSF-wild.mp4` was the same with crashes; the user does not want those. The user's songs for later films: Sugarman 3, "Funky So And So"; Hound Dog Taylor, "Sitting At Home Alone".

- "100 Metre Dash" was cut at 139.525 beats a minute. Measured again with `song.py --beats` on 2026-12-27, 104.63 fits better (strength 1.71 against 1.44): the cuts of `ReDSF-fast.mp4` fall on sixteenths, but mostly beside the beat. A new version would need the other tempo.

The free version (21.2.2) lets no program in from outside: that is only in Studio. What it does allow:

- **By hand:** `python rebase/film/showcase.py <plan> --paste "name of a new timeline"` puts the whole edit on the clipboard as one line of Lua. In Resolve: any project open, Workspace > Console, Ctrl+V, Enter. After 20 to 50 s the timeline is there, in the project "ReDSF showcase". Do not play or click in Resolve meanwhile.
- **MCP `dsf-resolve`, ours, works with the free version** (2026-12-27): `resolve_server.py` types Lua into the window of the Console and reads the answer there, the way a screen reader for the blind would (Windows UI Automation, `resolve_console.ps1`). It does not touch the keyboard, the clipboard or the window in front, and puts nothing into Resolve's process. Since 2026-12-29 `start` opens the project and the Console itself (`resolve_open.ps1`) and `finish` closes Resolve and plays the film.
  **Long edits go in parts** (2026-12-27): Resolve ended with a crash dump in the same second in which it got 147 cuts at once, 51 had been fine. `cut` now lays 40 clips at a time, then effects and captions by 20; on the stand-in the timeline is the same as in one piece.
  Tools: `state`, `cut`, `render`, `rendering`, `look`, `run`, `start`. An answer takes 0.07 s. Tests: `check_resolve.py` (without Resolve), `check_resolve.py live` (asks the running one, changes nothing).
  **Not into the process** (the user's question): an injected library would go around Blackmagic's lock on scripts and could take Resolve down with an open project. It would give nothing that the Console does not.
- **MCP by others**, looked through on GitHub on 2026-12-27 at the user's request, nothing installed, all MIT: hiteshK03/davinci-resolve-mcp and apvlv/davinci-resolve-mcp need Python scripts, which the free version has not run since 21.1. flamexnreal/davinci-resolve-ai-bridge-mcp works through files with a Lua script, tried by its author only on macOS. emircbngl/davinci-resolve-mcp-free types into the Console too, only on macOS: the same idea as ours, no code taken.
  Before that: [davinci-resolve-lua-mcp](https://github.com/saadk408/davinci-resolve-lua-mcp) 0.2.0 was downloaded and read, not run; it does not work with the free 21.2.x (`fusion:SavePrefs` and `loadfile` are gone). [davinci-resolve-mcp](https://github.com/samuelgursky/davinci-resolve-mcp) is for Studio.

The user's own projects are never changed: `cut` saves the open one and goes over to its own. The interface was renamed in 21 (`GetSettings`, `SetProperties`): its description is in `Support/Developer/Scripting` in Resolve's folder in ProgramData.

## Checked and not

Checked: `check_mcp.py`; the editor through `--remote` (`key`, `film`, `menu film`, and `rows`, `row TEXT`, `row > TEXT` for a row of the menu, `people` first): cars and people added, moved, cued, taken out, undone, a drive made for a second car, scene 11 opened with one person more; keep, open, change hour and weather, cut, own point, undo, record, leave; `open NAME` with a film whose drive is missing: made in 10 s, then the film opens by itself; the two sample films by eye and for jumps between pictures (only at cuts). **Not checked: the editor by hand in the real window, there also films with people whose drives are missing (`--remote` loads no people).**

Next: the user's verdict.

## TikTok: one chase in 30 seconds

Maximum 30 seconds including titles. Portrait 1080 x 1920 at 60 fps, 1800 frames. English captions, licensed beat, no radio music. Match separate takes by direction and speed. Storyboard only.

| Seconds | Picture and sound | Caption |
|---|---|---|
| 00-02 | Open mid-jump off a ramp truck. Land on the beat with police lights behind. | Remember Driver: San Francisco? |
| 02-06 | Wipe across the same bridge turn in Original, Console and Modern with RT. Keep daylight fixed for comparison. | ReDSF / New fan engine / Original > Console > Modern |
| 06-09 | Hold the same skyline view as daylight turns to night, rain, lightning and snow. | Day / Night / Weather |
| 09-13 | Boost through traffic, slide past pedestrians, collect a token. Keep HUD and chase lights visible. | 130 film tokens |
| 13-16 | Charge ram, hit a car, replay glass and a falling lamp post in slow motion. Drop the beat on impact. | RAM |
| 16-22 | Unbroken Shift rise, target card, dive into another moving car. Hear the wind and new engine. | SHIFT / Now drive it. |
| 22-26 | Two seconds each for Beyond the original and a replay editor orbit. | Optional mods / Replay editor |
| 26-30 | Approach the ramp truck. Show ReDSF over gameplay, hold both lines, end one frame before the opening jump. | Free roam / No missions yet / Requires your own PC 1.04 copy |

No garages, car selection, vehicle counts or car showcases. Vehicles appear only in gameplay. Keep captions clear of the HUD. If the Shift take needs more time, shorten the menu shot. Leave detailed settings and unfinished cutscenes for separate clips. Close ReDSF before opening Resolve.

### Engine direction for the 30-second cut

Build the shots in ReDSF. Use Resolve only for assembly, titles and audio mix. Deliver 1080 x 1920 at 60 fps. For cinematic shots use quality=film, fps 60, samples 64, shutter 270, blend 1. For gameplay use fps 240, samples 1, blend 4 for 60 fps output. Test fast edges at full size before the full render. Use sharp single samples for legible menu and HUD overlays if needed. Frame ranges below include both endpoints.

| Frames | Engine direction |
|---|---|
| 0-119 | Continue the closing rail shot through the jump. Cut on touchdown to a low body mount (hub) for the suspension kick. Carry the siren across the seam. |
| 120-359 | Repeat one take with identical crane motion. Render Original vs Console and Console vs Modern as two moving 18-degree splits. Join on full-frame Console, matching camera time. |
| 360-539 | Use cam=free with keyed position and FOV for a gentle skyline push. Fade the hour alone to move the sun, then cut on lightning from rain to snow. |
| 540-779 | Use --play for HUD and token pickup. Match the slide to a roadside rail pass from the saved drive. Cue a patrol actor to cross behind and briefly track it with on= in the cinematic insert. |
| 780-959 | Keep live ram charge audio. Time the replay speed curve 1,0.25,1 around contact. Pull focus from the foreground to the hit (stop=2.8), add a short roll on impact. Check actual glass breakage before locking the edit. |
| 960-1319 | Stay in --play for the entire Shift including targeting, dive and sound. No simulated zoom. Select a nearby target to fit six seconds. |
| 1320-1559 | Capture the actual Mods page for 120 frames, then cut from the editor preview to the same full-screen orbit around the crash with hold=1 and changing distance for a dolly zoom. |
| 1560-1799 | Begin one continuous rail shot with slide=-3,3 and ease=1. Render through the airborne opening in one pass. Split that clip at takeoff and put its tail at frame zero. Keep titles clear of the seam. |

Check the last 30 frames followed by the first 30 twice for duplicate frames, exposure jumps and audio clicks. Confirm 1800 frames, no garage or selection footage, and readable Shift UI. Camera positions, timing and render quality still need a footage test.

## Switch Sides (2026-12-30)

The user wanted new footage instead of repeating the showcase above. A night patrol in rain, Shift into traffic, then a scripted two-car pursuit. No garage or vehicle catalogue. The chase is cued for the film, not an automatic consequence of Shift.

Local Resolve project ReDSF Switch Sides, timeline Night pursuit. The local MCP client in engine/films/t30/mcp_cut.py assembled seven cuts on V1, four alpha captions on V2 and sound.wav on A2. Keep the linked files in t30. Gameplay uses 240 fps with blend 4. The wet and run inserts use 64 samples, shutter 270 at 60 fps. Original beat from pulse.py. The engine is closed before Resolve. The comparison server was already down when checked.

Resolve export engine/films/ReDSF-Switch-Sides.mp4, H.264 and AAC, 19 seconds, 1140 frames, 1080 x 1920 at 60 fps. Resolve declined the requested bitrate and wrote 71.3 Mbps video. Measured -13.9 LUFS and -2.7 dB true peak. Not published.

## Long Way Home

The user wants a scenic 40-second film with fresh framing. No em dashes, slogans between shots, vehicle selection or garage. Separate sports car photos are for Discord only. Local camera script in engine/films/LongWayHome.film, with 24 stills checked. The earlier drives supply traffic and road motion. Golden hour in Modern, dry, 1080 x 1920, 60 fps, 64 samples, shutter 270. Do not start Resolve until the engine closes.

| Seconds | Picture | Sound and edit |
|---|---|---|
| 0 to 4 | Golden Gate reflected in water. Put Driver: San Francisco above What you missed at 100 mph from 0.25 to 3.60. Alternative line The side you never saw. | Water. Bring in tyres one second early. Match red reflection to the road stripe. |
| 4 to 9 | Rise over a sunlit bend as a blue car passes. | Clean guitar enters with the passing car. |
| 9 to 14 | Descend towards the overpass under the clouds. | Add bass. Match the overpass across the cut. |
| 14 to 19 | The sky disappears from the bonnet in shadow, then returns. | Drop guitar under the span. Keep the engine echo. |
| 19 to 24 | Glide above the roofs against the light. | Distant streets. Cut from a tower edge to red steel. |
| 24 to 30 | Low road view between bridge cables. | Tyres and wind. Last chord at 29.7. |
| 30 to 40 | Reveal the bridge from the bay. Small ReDSF mark from 33 to 35.5. Tilt down from 35.8 to 39.6. | Let water carry across the loop. Match camera and take time at the seam. |

Local screenshots in engine/films/GoldenHour under PNG and Discord. The landscape shots use wider framing, including an extra harbour view. Keep the files local. Nothing posted.

GoldenHour/Cars in each output set contains Murcielago SV, Skyline R33, Sport Quattro S1, Gallardo, GT-R and R8. All six 3840 x 2160. Largest of all 30 JPEGs is 2.43 MB. Stills only, not part of the edit.

### Long Way Home: the finished film (2026-12-30)

**All films and recordings in `engine/films` (198 videos, 14 GB, also 0.1.3, Switch Sides, scene66) went to the Recycle Bin on 2026-12-30 at the user's word.** Drives, `.film`, `.play`, scripts, music and the stills of GoldenHour stayed. The Resolve projects have lost their footage.

ChatGPT recorded the shots and wrote the first scripts, Claude did the rest. Files in `engine/films`: `ReDSF-Long-Way-Home.mp4` (59 Mbit/s), `-upload` (72 MB, for TikTok), `-small` (720 x 1280). Resolve project ReDSF Long Way Home, timeline Golden hour gold; keep `home40`, the project links to it. Python scripts there: `shots` (records what is missing), `gold_titles`, `mix`, `edit_gold cut` and `draw:NAME`.

- Captions in the letters of our logo: DRIVER SAN FRANCISCO, WHAT YOU MISSED, AT 100 MPH; the mark ReDSF at 33 s. The first try in Arial (`Open`, `Mark`, `titles`) is not used.
- Sound: the engine's own sound of each shot, bay and guitar made by ChatGPT's sound tool (not from the game; its terms of use not read). The guitar rests under the span, comes back on the cut at 19 s, last chord on the cut at 24 s. One limiter over all three stems.
- Shot 6 had a flickering grid on the dark road at the lower edge for 2 s: smoothed there with a soft mask (`Gate-Clean.mov`), not repaired in the engine.
- The end runs into the beginning: last and first picture nearly the same.
- Judged by contact sheets, single pictures and measurements, not by listening. **Rejected by the user the same day ("ogólnie kiepski film").** Not published, do not go on with it. Claude's own reading of why: four seconds of water at the start, seven slow shots, no drift, Shift, chase or blow, a generated guitar and not the funk of the game. A next film was offered (15 to 20 s, action from the first picture, a song from the queue); the user: not now.

## The chase for TikTok (in progress, 2026-12-30)

ChatGPT (Codex) does the work, Claude directs and checks: the user's wish. Everything lies in `engine/films/ChaseTikTok` (only on the disk), the plan is `rebase/film/plans/chase.py`.

- **Stands:** `draft2.mp4`, 50 s, 1080 x 1920, few samples: crows, a man gets into the Challenger (new film cue `enter` in `cast.rs`, ours, not the game's), police through the whole chase, four kinds of weather, the jump off the ramp truck in slow motion, bridge. Claude saw a picture a second, not the motion or the sound. The user has not judged draft2.
- **The user about the first draft:** the police vanish, strange cuts, he does not get into the car, no animation, ugly; about 50 s, try harder.
- **Next:** draft3 after `ChaseTikTok/brief/brief5.md` (closer camera at the door, night, first second, cameras, end; the 19 moods of the original as a scene, a wish of the user). Then Claude checks, then the final film after `stage2-notes.md` there: 64 samples, shutter 270, motion blending, Resolve with the user's own effects.
- **Broken off:** the last command, `chase.py try3`, did not finish. Look first at the end of `chase.py` and at `_work/three`: something may be there twice or half.
- **Go on**, from the main folder: `codex exec -c sandbox_mode='"workspace-write"' -c model_reasoning_effort=medium resume SESSION - < rebase/engine/films/ChaseTikTok/brief/brief5.md`, SESSION from `brief/session.txt`. ChatGPT has the MCP `dsf-resolve` since 2026-12-30, not tried yet.
- Song: Maps, "Let Go Of The Fear"; cross it out in the list when the film is finished.
