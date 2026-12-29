# Post for the Driver: San Francisco community (draft, 2026-12-29, not published)

Probably r/driver; also good for the discussions on Steam. Picture: `docs/readme/cars.jpg` of uni-ReDSF (six converted cars, taken in the engine).

**Title:** ReDSF, a fan-made engine for Driver: San Francisco, now has a Mod SDK and a tool that imports cars from other games

**Text:**

ReDSF is a new engine that loads the city, cars and sounds from your own PC copy of Driver: San Francisco. It is an early version: you can drive around the whole city, but there are no missions and no story yet.

Two things are new for people who like mods.

**These mods work in ReDSF only, not in the original game.**

**1. Mod SDK**

It is part of ReDSF 0.1.3, so there is nothing else to install. A mod is a folder that can change textures, handling and places, and add cars. You switch it on in the menu.

- `mod.bat new "My mod"` makes a folder with examples
- `mod.bat check` tells you what is wrong with a mod
- `mod.bat cars` lists the cars of the game with their numbers
- `mod.bat handling 62` shows what a car drives with
- `mod.bat textures 62 FOLDER png` writes out a car's textures from your own copy

Making a car faster is one line in a text file: `62 power *1.2`.

**2. uni-ReDSF, the car importer**

It turns a car from another game into a ReDSF mod: model, textures, paints, lights, and where the other game has them also weight, engine and gears. ReDSF makes the handling from those numbers.

- **Assetto Corsa:** works, tested on 4 cars
- **BeamNG.drive:** works, all 52 cars with wheels and one mod converted, two of them looked at in ReDSF
- **GTA V car mods:** works, tested on 2 cars. The game's own locked archives are not opened
- **Forza Horizon 2 (Xbox One):** works, all 354 cars are read
- **Other Forza games:** written, but never tried on a real car
- **Your own model (.obj, for example from Blender):** works in the tests

What is missing:

- Imported cars have no dents, no driver, and front lights that do not glow
- They sound like the nearest car of Driver
- The SDK cannot change city models, sounds or music yet
- The importer is a command line program, and there is no ready download yet: you build it with Rust

You need your own copy of each game. Please do not share converted cars without a yes from whoever made them.

Most of the code was written by an AI (Claude) that I direct. Both are free. The importer is open source (MIT), the engine is not. This is a fan project and has nothing to do with Ubisoft.

- ReDSF 0.1.3: https://github.com/Refilewski/ReDSF/releases/tag/v0.1.3
- How to make a mod: https://github.com/Refilewski/ReDSF/blob/main/docs/SDK.md
- Car importer: https://github.com/Refilewski/UNI-ReDSF
- Discord: https://discord.gg/GfZVqTF85T

If you try it, tell me which car or mod you want to see first, and what broke.
