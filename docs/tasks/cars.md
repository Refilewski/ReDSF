# Cars of other games, mods, Blender

Old chapter: 2.4. Facts: ../MODS.md, ../SDK.md.

- [~] Cars of other games as mods (the user, 2026-12-29: one importer, a repository of its own, `../uni-ReDSF` beside this one): the engine reads one format (`carfile.rs`, `../MODS.md`), and makes the handling out of the car's real numbers (`handling.rs`). Tried on real cars and seen in the engine: Assetto Corsa, Forza Horizon 2, BeamNG.drive, Grand Theft Auto V (Legacy, Enhanced, FiveM), `.obj`. Its README has the table. Left:
  - a real car of a newer Forza (Horizon 3 to 6, Motorsport 5 to 8, unpacked) and of Forza Horizon 1 or Motorsport 4: written, no copy here
  - getting away from a standstill: 13 % off in the middle, no better than the nearest car as it is
  - front lamps that glow, dents, the page in the menu, two-tone paint of BeamNG, Need for Speed
  - a window for it: not now (the user, 2026-12-29)
- [ ] **A bigger Mod SDK: everything the engine can do can be changed by a mod** (the user, 2026-12-29). Today a mod is data only (`../MODS.md`, `../SDK.md`). In stages, each useful alone:
  1. a list of what the engine can do and which of it a mod reaches today; then the missing ones as data: weather, hours and moods, looks and quality, cameras, traffic, people and police, damage, boost, ram, Shift, sounds and music, interface, places in the city, scenes for films ("The film engine", step 5)
  2. [x] scripts for behaviour: written and tested 2026-12-29 in Lua and Rust (`../SDK.md`, "Scripts"), not judged. Left:
     - C and C++: the example was never compiled; needs the wasi-sdk or clang, ask the user before the download. C#: not tried, may be too large for the room
     - what scripts do not reach: goals and marks on the map, small challenges of their own, menus, single people, where other cars and the police drive to, sounds and models of their own, an own order of the mods
  3. a described interface with a version number, examples, `--mod` commands that check a mod, messages that name the file and the line; two mods that change the same thing are named
- [~] **Protection against harmful mods** (the user, 2026-12-29): written and tested, `../MODS.md`, "Protection". Left:
  - when the program unpacks zips one day: names inside it and what it unpacks to
  - the page Mods with a refused mod looked at by eye; Linux and macOS
- [ ] A garage with names and order: plate, height, camber, tyres, colour of the lights, stickers, saving a look as a file
- [ ] Textures made in Blender for Modern (details below; the user: "later")

## Cars from Forza

**Cars from Forza, ported into the engine** (the user, 2026-12-28: "we do it"). Begin with driversf-forza (MIT): its converter `forza2dsf` puts Forza's cars into the original game; whole copy: `git show 11a3d25:rebase/lib/driversf-forza/<file>`. Everybody uses the files of their own copy of Forza: no model, texture or sound of it goes into the repository or a release. The source is Forza Horizon 2 for Xbox One (the user, 2026-12-28). `forza2dsf` in our copy knows only the Xbox 360 files; the version of the end of December reads Forza Horizon 4 too, whose format is close, but its reader is GPL-3.0 (ForzaTech-extraction-tools), so nothing of it is taken; the format comes from what the FH2 modding community knows. Proposal: the engine takes the cars directly, not through Driver's format, so that shape and materials stay whole. First step: one standing car (shape, paint, glass) beside the same car of Driver.
**How it is built (the user agreed on 2026-12-28; the work itself is for later):** no program of its own. In the menu, Cars, "Add cars from Forza": choose the folder with the unpacked files (remembered like the game's), tick cars or take all, a bar shows the progress while one can drive on, finished cars appear in the list. The work is done by a second copy of ReDSF in the background, as with the small pictures of the cars, so a mistake there does not stop the game.
Each car is one file in `cars/` beside the program, in a format of ours with the version of the importer (old ones are offered to be made again); deleting the file removes the car. Other sources, for example Blender, can write the same format later.
Order: the command alone first (`ReDSF --import-car`) with one car, then lamps, wheels, the cabin and driving, the menu only when the cars look right, damage last. The program does not unpack Forza's files, and the text for players has to say so.

## Textures from Blender

**Textures made in Blender, for Modern** (the user, 2026-12-28: "later"). An idea, not worked out: make or bake better surfaces (colour, roughness, relief) in Blender and use them only in Modern. Original and Console stay as they are. The user once saw no change from 4x textures, so try it first on what the chase camera sees: road, facades.

- [ ] A script of a mod may use 100 ms of every picture for ever (`script.rs`) and the player blames the engine: a budget, for example 2 ms on the average, a warning with its name, then off (read 2026-12-31)
- [ ] The README of `../uni-ReDSF` still calls the release that reads its cars "the next one"; 0.1.3 already does (read 2026-12-31)
