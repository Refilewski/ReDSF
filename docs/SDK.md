# Mod SDK: making mods for ReDSF

Written on 2026-12-29. What a mod is and what each of its files says: `MODS.md`. This is how to make one. The tools are in the program itself (`rebase/engine/src/sdk.rs`), so nothing else has to be installed; `mod.bat` (in the package, in the repository `rebase/sdk/`) starts them on Windows. On Linux and macOS: `./ReDSF --mod …`.

| Command | What it does |
|---|---|
| `mod.bat new "My mod"` | a new folder in `mods`, with every file and examples that count once their `#` is gone |
| `mod.bat check` | reads all mods, or the one that is named, and says what is wrong: names and formats of textures, numbers the game does not have, lines that are not understood, broken cars. Exit code 1 when something is |
| `mod.bat cars` | all cars of the game with their numbers |
| `mod.bat handling 62` | what car 62 drives with: first the names, then every number that is not 0 |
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

## Passing a mod on

Zip the folder. **What belongs in it is only what you made:** no untouched pictures of the game, no cars or pictures of other games or other people without their yes. A mod holds data only, so nobody can catch anything with it.

**Tested:** three unit tests (`sdk::tests`), and every command by hand on 2026-12-29. **Missing:** models of things of the city, sounds, music, an order of the mods chosen by the player.
