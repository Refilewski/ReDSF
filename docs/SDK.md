# Mod SDK: making mods for ReDSF

Written on 2026-12-29. What a mod is and what each of its files says: `MODS.md`. This is how to make one. The tools are in the program itself (`rebase/engine/src/sdk.rs`), so nothing else has to be installed; `mod.bat` (in the package, in the repository `rebase/sdk/`) starts them on Windows. On Linux and macOS: `./ReDSF --mod …`.

| Command | What it does |
|---|---|
| `mod.bat new "My mod"` | a new folder in `mods`, with every file and examples that count once their `#` is gone |
| `mod.bat new "My mod" lua` | the same with a script to begin with; also `ui` (Lua with a panel and a menu), `pages` (looks through the game's own interface), `rust` and `c` |
| `mod.bat pages [WORD]` | every page of the game's own interface; `mod.bat pages PACKAGE/BLOCK/PAGE`: the objects, scenes and shapes of one |
| `mod.bat names` | everything a script can read, change and hear of |
| `mod.bat check` | reads all mods, or the one that is named, and says what is wrong: names and formats of textures, numbers the game does not have, lines that are not understood, broken cars, mistakes in a script, which runs for five steps on made-up values. Exit code 1 when something is |
| `mod.bat cars` | all cars of the game with their numbers |
| `mod.bat handling 62` | what car 62 drives with: first the names, then every number that is not 0 |
| `mod.bat film` | the example films |
| `mod.bat film new NAME EXAMPLE` | a copy of an example, to change |
| `mod.bat film check NAME` | is the film written well, and when each shot begins |
| `mod.bat film look NAME` | a small picture of the middle of each shot, `NAME-1.png` and so on |
| `mod.bat film record NAME` | the film as an MP4; needs `ffmpeg` on the PATH |
| `mod.bat textures 62 FOLDER png` | the pictures of car 62 out of your own copy, each with its number as name, also as PNG to look at |
| `mod.bat textures city FOLDER` | the same for the city: the 178 shared pictures, 45 MB. The ground and walls that belong to one part of the city only are not among them |

The game is only read. The program refuses to write pictures into its folder.

## A first mod

1. `mod.bat new "My mod"`, then write your name into `mod.txt`.
2. **Driving:** in `handling.txt` take the `#` away in front of `62 power *1.2`.
3. **A texture:** write out the pictures of a car, find yours among the PNG, change it and save it as DDS: DXT1 (BC1), or DXT5 (BC3) when it has alpha, with mipmaps, both sides multiples of 4. It may be larger than the game's. Put it into `textures/` under the same 16 digits.
4. **A place:** a line in `places.txt`.
5. `mod.bat check`, then switch it on in the menu under Mods and start again.

## A car

Cars are made by **uni-ReDSF**, a program in a repository of its own: out of Assetto Corsa, BeamNG.drive, cars of mods for Grand Theft Auto V, Forza (Horizon 2; others written but not tried on a real car), or out of a model of your own (`.obj` from Blender; its `docs/own-car.md` says how to name things). It writes a whole mod. Beside the car lies `cars/NAME.specs`: what it weighs, its engine and gears in real units, as text you can change; ReDSF makes the handling from it (`MODS.md`). `mod.bat check` shows the car's number, which `handling.txt` can use. The format for other tools: `FORMATS.md`, "Cars of mods".

## A film

A film is one text file, `NAME.film`, in the folder `films` (in the program: the editor, "Folder with the films"). It holds the whole scene: how the cars drive, who else is there, what happens at which second, and the cameras. Nothing of the game is in it, so the file alone can be passed on: whoever has the game gets the same film.

1. `mod.bat film new first meeting`. The five examples: `chase` (two police cars), `meeting` (a parked car, open doors, people), `compare` (upright, the look of 2011 beside Modern, night and rain), `camera` (rails, focus, dolly zoom, crane), `scene` (a cutscene of the game, cut anew).
2. `mod.bat film look first`. The program makes the drives first, about 10 s each, then the pictures.
3. Change the text and look again. A changed line `drive` needs a new name for the drive: one that is there is never written over.
4. `mod.bat film record first`, or open the film in the editor.

| Line | What it says |
|---|---|
| `drive a at=x,z,heading car=62 seconds=17 wild=0.3 traffic=16 people=0` | the program drives by itself and keeps it as `a`; `place=1` instead of `at`; also `body`, `paint`. `wild` 0 is calm, 1 sideways |
| `drive b after=a gap=12 car=271 seconds=17` | behind the car of `a`, in the same traffic. `after=a,c` avoids both |
| `take a` | the drive the film is about; the seconds of shots and cues are those of this drive |
| `take scene:66` | a cutscene of the game instead of a drive, read from the copy of whoever draws the film. `mod.bat film scenes` lists all 88, with a number its cameras and cars. `cam=game` is the game's camera, `on=car9` another car of the scene. No `shot` at all: the whole scene. With `cam=game` the game's own film lies over it, with music and voices, where the scene has one; `movies 0` leaves it out. Faces are missing |
| `actor cop take=b`, `actor red car=171 at=x,z,heading`, `actor ann person=3 at=x,z,heading` | a car that drives, a parked one, somebody on foot |
| `by=second,left,ahead,turn` instead of `at` | beside the place where the car of the film is at that second; right is below 0. For somebody on foot `walk` and `face` then count from there too |
| `cue 1 red open left 0.8` | at second 1; also `shut`, `blink`, `siren on`, `brake on`, `horn`, `walk 1,2 3,4 speed=1.4`, `face 90`, `act NAME` |
| `shot from=3 to=6 speed=1,0.3,1 cam=side on=ann` | a shot; lists are values it goes through; `on`: whom the camera follows; `loose=1`: it does not turn with them |
| `change 4 fade 1.5 hour=night weather=rain` | from second 4 of the film; `cut`, `fade` or `wipe` |
| `size`, `fps`, `style`, `against`, `split`, `music` and the rest | the picture and the sound |

Every word stands at the top of `rebase/engine/src/film.rs`, `cast.rs` and `recipe.rs`; `ReDSF.exe --cast` lists cars, people and animations. `#` begins a remark; the editor in the program does not keep remarks. With a mistake the program names the line.

**The same line gives the same drive**, to the last byte (tried once, the same program on one computer). The name of the drive counts too. Another version of the program may drive differently: then look at the shots again, places given with `by=` move along.

## Scripts

Written on 2026-12-29 (`rebase/engine/src/script.rs`, the game's side `modding.rs`). A script changes what happens while driving. The names are the same in every language; **the list is `mod.bat names`**, made from the program itself, so it is always the one that counts.

```lua
redsf.on("landed", function(e)
    redsf.set("message", string.format("%.2f s in the air", e.time), 2)
    redsf.set("boost.points", redsf.get("boost.full"))
end)
```

| Language | File in the mod | State |
|---|---|---|
| **Lua** ([Luau](https://luau.org)) | `main.lua`; more files as `lua/NAME.lua`, taken in with `require("NAME")` | works |
| **Rust** | `main.wasm`, built for `wasm32-unknown-unknown`; `mod.bat new NAME rust` writes a project | works |
| **C, C++** | `main.wasm` made with clang; `mod.bat new NAME c` writes `redsf.h` and an example | **never compiled**: there is no clang for WebAssembly on the computer it was written on |
| **C#, Go, Zig, AssemblyScript and others** | `main.wasm`, when the language can make one that needs nothing but the module `redsf` and, at most, simple functions of WASI preview 1 | not tried. C# makes files of many megabytes and may need more than there is |

There are no `.dll` mods and there will be none: a library can do anything to the computer.

- **Read** with `redsf.get(name)`: the car and every number of its handling, boost, what the player presses, camera, picture, the 16 nearest cars, police, money.
- **Change** with `redsf.set(name, values…)`: place, speed, damage, paint and handling of the car, another car, boost, the player's input, pace of time, traffic, people, every setting of the picture (hour, weather, mood, quality), camera, Shift, other cars, texts, panels and menus on the screen, sounds, music. An unknown name or a wrong number of values is a mistake that names the line; an order that does not work out is written into the log.
- **Hear of** with `redsf.on(name, function(e) … end)`: a key, a hit, a wreck, another car, Shift, a chase, a token, a jump and so on; `step` comes once a picture.
- `redsf.keep(name, value)` and `redsf.kept(name)` keep up to 200 values from one start to the next (`save/mods-kept/` beside the program). `print` writes into the log.

A script reads a copy of the state and leaves orders; the game carries them out after it has ended. So nothing a script does can break the engine in the middle of its work, and what is set shows in `get` in the next step. Nothing is written into the player's settings or progress. In the menu, photo mode, the film editor and recordings scripts stand still. Two mods that set the same thing: the later one in the alphabet wins.

**In WebAssembly** the module exports `redsf_start()`, `redsf_step(f64)` and `redsf_event(i32)`, those it needs, and its `memory`. It gets from the module `redsf`: `get_number`, `get_text`, `set`, `log`, `keep`, `kept` (`rebase/sdk/scripts/c/redsf.h` says how). Texts are UTF-8 with a length, the values of `set` stand one in a line. The number of an event is its place in the list, its fields are read as `event.NAME`.

### An interface of its own

Written on 2027-01-01 (`modding/forms.rs`, drawn by `menu/forms.rs` in the look of the Modern menu). `mod.bat new "My mod" ui` writes an example: a board with the speed, and a menu on U.

```lua
redsf.on("key", function(e)
    if e.name ~= "U" then return end
    redsf.set("ui.menu", "main", "My menu")
    redsf.set("ui.row", "main", "repair", "Repair the car", "")
end)
redsf.on("ui.row", function(e)
    if e.row == "repair" then redsf.set("car.repair") redsf.set("ui.away", "main") end
end)
```

| Order | What it does |
|---|---|
| `ui.panel` name, x, y, width, height | a dark pane with a yellow edge |
| `ui.text` name, x, y, size, words | like `text`, but it lies in order with the other pieces |
| `ui.bar` name, x, y, width, height, how full (0 to 1) | a bar |
| `ui.picture` name, x, y, width, height, file | `ui/FILE.png` of the mod, at most 1024 x 1024 and 4 MB, its name of letters, digits, `-` and `_` |
| `ui.button` name, x, y, width, height, words | a button; the event `ui.button` has its `name` |
| `ui.hold` 1 or 0 | gives the buttons of this mod the pointer, the arrows and Enter, or gives them back |
| `ui.colour` name, red, green, blue, cover | another colour for a piece |
| `ui.away` name | takes away the piece or menu and all whose names begin with it and a dot: `board` takes `board.bar` along |
| `ui.menu` name, title | opens a menu at the right edge |
| `ui.row` menu, row, words, value | a row; the same names again change it. The event `ui.row` has `menu`, `row` and `by`: 0 chosen, -1 left, 1 right (only with a value) |

- The screen is 720 high and `ui.wide` wide (1280 on 16:9). What was made first lies below; the same name again changes a piece in its place.
- A menu takes the arrows, Enter and Esc, the mouse, and on a pad the cross, A and B. All other keys still drive. **Esc always leads out**; the script hears `ui.closed` with the name of the menu (empty for buttons).
- Only the script that made a button or a menu hears of it. While the game asks something itself (a lost mission, the question before an activity), in its own menu and in photo mode they get no keys.
- Limits for each mod: 64 pieces, 16 pictures, 4 open menus, 32 rows in each. An order too many is written into the log and not done. A script that is switched off takes everything of its own along.
- `mod.bat check` presses every button and every row that the script shows in its first steps, so a mistake in them is found without the game.

### The game's own pages

Written on 2027-01-02 (`pages.rs`, read by `scenes.rs`). A mod can show every page of the original's interface, run its animations and use its objects as buttons: 330 pages with 3666 scenes, from the pause menu, HUD and garage to the lobby of online and the menus of split screen. They come out of the player's own files; nothing of them is in ReDSF or in a mod.

`mod.bat new "Look" pages` writes a mod that goes through all of them with P. Its list `lua/pages.lua` is made from your game: it belongs to the game, do not pass it on.

```lua
redsf.set("ui.page", "menu", "SplitScreen/SplitscreenMenus/SS_01_main_menu")
redsf.set("ui.play", "menu", "menu_in", 0)
redsf.set("ui.say", "menu", "SS_01_main_menu_title", "MY MODE")
redsf.set("ui.touch", "menu.free", "menu", "SS_01_main_menu_line_3")
redsf.set("ui.hold", 1)
redsf.on("ui.button", function(e) if e.name == "menu.free" then redsf.set("ui.away", "menu") redsf.set("ui.hold", 0) end end)
```

| Order | What it does |
|---|---|
| `ui.page` name, PACKAGE/BLOCK/PAGE | shows a page, with its scene `Main`. Many stay empty until the scene that brings them in has run (`menu_in`, `intro`) |
| `ui.place` name, x, y, size | where it stands; 1 is the game's size. Without it: in the middle |
| `ui.play` name, scene, 1 or 0 | an animation, again and again or once. At its end it stays |
| `ui.frame` name, scene, frame | a scene stands at a frame: the game's bars work so |
| `ui.stop` name, scene | takes the scene away again |
| `ui.say` name, object, words | `ID:216841` is the game's text with this number, in the player's language |
| `ui.show` name, object, 1 or 0 | the object and all that hangs on it |
| `ui.put` name, object, what, number | `x`, `y`, `width`, `height` (of 1280 x 720), `turn`, `wide`, `high`, `red`, `green`, `blue`, `cover`; goes above what the scenes say |
| `ui.wear` name, object, shape | another shape of the block on it |
| `ui.touch` name, page, object | the object is a button, wherever it goes; `ui.area` name, x, y, width, height: a place that is one. Needs `ui.hold` 1 |

- The event `ui.over` says which button is chosen: play the page's `select` scene then. `ui.button` comes when it is pressed.
- `ui.away` and `ui.colour` work on pages too. Pages lie below the other pieces and below the game's instruments; `hud` 0 hides those.
- At most 8 pages for each mod. They are read beside the game, about 25 ms; orders given meanwhile wait.
- `mod.bat check` tries the names of pages, scenes and objects on your game.
- Not in them: what the game's program does with a page (which row leads where), 3D objects, tracks that change a picture or a font.

**The room.** No files, no network, no programs, no clock but the game's, no bytecode. At most 64 MB of memory; 2 s to begin and 0.1 s a step in Lua, a counted number of instructions in WebAssembly; 256 orders a step, 200 lines in the log. A script that breaks a limit or makes a mistake is switched off for this start, its changes to picture, camera and pace are taken back, and the log says why.

`api = 1` in `mod.txt` says which interface the mod is made for. The number grows when something is taken away or changes its meaning; a mod for a newer one does not run its script.

**What a script cannot change yet:** the rules of the physics (only their numbers), new models and sounds, the player's money and progress (on purpose), missions and goals of its own on the map, single people on the street, where the police and other cars drive to, shaders. So the SDK does not reach the whole engine; what is left stands in `TODO.md`, 2.4.

Tested 2026-12-29: `script::tests` (scripts without an end, without a limit of memory, with damaged bytes, reaching outside the mod or their memory), and in the real window every order there is, read back afterwards, beside a script without an end and one in Rust (`check_script.py`). The interface, 2027-01-01: `modding::forms`, `menu::forms`, `script::tests`, `compare/plays/ui_script.play`. Not tested: C, C++, C#, Linux, macOS; menus of scripts with a real pad, in VR and on touch screens.

## Passing a mod on

Zip the folder. **What belongs in it is only what you made:** no untouched pictures of the game, no cars or pictures of other games or other people without their yes. ReDSF refuses a mod with programs or links in it (`MODS.md`, "Protection"), so leave tools and shortcuts out of the zip. That makes a mod much safer, but it is no proof.

**Tested:** three unit tests (`sdk::tests`), and every command by hand on 2026-12-29. Films: unit tests, `rebase/film/check_mcp.py`, the first four examples by eye, `mod.bat film` with one of them recorded (9.3 s of 1080p60 in 11 s); on Linux and macOS not tried. **Missing:** models of things of the city, sounds and music of one's own, an order of the mods chosen by the player.
