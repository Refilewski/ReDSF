# Mods for ReDSF

Written on 2026-12-28, not judged by the user yet. Code: `src/mods.rs`. This is about our engine.

**How to make one, with tools: `SDK.md`.**

A mod is a folder with data, never a program: whoever takes one cannot catch anything with it. It lies in `mods/` beside `ReDSF.exe` or in any folder above it (`DSF_MODS_DIR` names another one). The menu lists them under "Mods", with a switch each, and opens the folder; a change counts from the next start. What is on stands in `mods.txt` beside the program. Pictures and films from the command line take only the mods named in `--mods a,b`.

| File | What | Needed |
|---|---|---|
| `mod.txt` | `name = …`, `by = …`, `about = …` | yes, may be empty |
| `textures/<16 digits>.dds` | takes the place of the game's texture with this number, in every style: city and cars. DXT1 or DXT5 with all smaller levels | no |
| `handling.txt` | one change of a car in a line: car, what, how much | no |
| `places.txt` | `Name = x y z direction`: more rows on the page Places. Metres, degrees | no |
| `cars/<name>.car` | a car of its own, in our format (`src/carfile.rs`). It stands in the list of cars under "Other" | no |

`#` begins a remark. A line that is not understood is left out and named in the menu and in the log; the rest of the mod works.

```
# handling.txt: the number of a car (menu, About), or * for all
62 power *1.2
*  grip  *1.1
62 p298  =35
```

`*` multiplies, `=` sets, a bare number is added. Names: `mass`, `power`, `top` (highest speed), `grip`, `brakes`, `steering` (lock), `gears`; any other number of the handling as `p` and its number (`FORMATS.md`). `mass` and `grip` stand for several numbers, so they can only be multiplied. Other cars on the street get the changes too, as far as they use those numbers.

Of two mods with the same texture the later one in the alphabet wins; changes of driving add up. Do not pass on textures taken from the game or from other people's work.

## Cars from other games

The user, 2026-12-29: one importer for the cars of Forza, Need for Speed, BeamNG and Assetto Corsa, as a mod, in a repository of its own (uni-ReDSF). The engine knows only one format for all of them (`FORMATS.md`, "Cars of mods"); **seen in the running engine on 2026-12-29**: three cars, Original and Modern by day and at night, one of them also in Console. Height on the road, paint, glass, stickers, plates and tail lamps are right; loaded in 1.3 to 1.5 s; the heaviest (303,000 triangles) costs 6.57 ms a frame against 6.42 for car 62 (1080p, Modern, RX 9070).

- uni-ReDSF writes a whole mod; put it into `mods`, switch it on under Mods and start again.
- There: shape, pictures, paints for the menu, wheels in their real size, lamps with the game's kinds, a box for collisions. The sound comes from a car of the game.
- **Missing:** dents and loose panels, a driver, front lamps that glow themselves at night (their light on the road is there).
- Cars of Assetto Corsa say nothing about dark corners, so the engine takes the means of cars 62 and 150 of the game (`carfile.rs`, `shade`).
- **Handling** (`src/handling.rs`, 2026-12-29): `cars/NAME.specs` says what the car is like for real (weight, engine, gears, steering). The engine takes the nearest car of the game and changes only what these numbers ask for, after driversf-forza (MIT). The number `like` in the car: 0 means "look for the nearest", anything else names the car. Measured on 28 cars that both Driver and Forza Horizon 2 have, each made without its own being known, middle error: 0 to 60 mph 13.0 %, 0 to 100 10.3 %, top speed 4.6 %, braking 3.7 %, turning 6.5 % (the nearest car as it is: 13.1, 9.4, 3.9, 4.9, 13.0). So turning and braking gain, getting away does not. Again: `check specs FOLDER` with such files, named by the number of the car.
- Seen in the engine on 2026-12-29 after Assetto Corsa: Audi RS6 and BMW i8 (GTA V), Ford Focus and Ibishu Covet (BeamNG), Golf 7 R (Assetto, from a zip). All drove off, Vulkan errors: 0.
- `handling.txt` works for it too: its number is made from the names of the folder and the file, 10000 to 59999.
- **Do not pass such a mod on** without a yes of the author: the shape in it belongs to the other game or to whoever made it.

**Tested:** two unit tests (`mods::tests`), and by hand one mod with 40 textures, twice the power and a place. **Missing:** models of things of the city, sounds, an order chosen by the user.
