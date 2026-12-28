# Mods for ReDSF

Written on 2026-12-28, not judged by the user yet. Code: `src/mods.rs`. This is about our engine; the graphics mod for the original game is in `../../mod/`.

A mod is a folder with data, never a program: whoever takes one cannot catch anything with it. It lies in `mods/` beside `ReDSF.exe` or in any folder above it (`DSF_MODS_DIR` names another one). The menu lists them under "Mods", with a switch each, and opens the folder; a change counts from the next start. What is on stands in `mods.txt` beside the program. Pictures and films from the command line take only the mods named in `--mods a,b`.

| File | What | Needed |
|---|---|---|
| `mod.txt` | `name = …`, `by = …`, `about = …` | yes, may be empty |
| `textures/<16 digits>.dds` | takes the place of the game's texture with this number, in every style: city and cars. DXT1 or DXT5 with all smaller levels | no |
| `handling.txt` | one change of a car in a line: car, what, how much | no |
| `places.txt` | `Name = x y z direction`: more rows on the page Places. Metres, degrees | no |

`#` begins a remark. A line that is not understood is left out and named in the menu and in the log; the rest of the mod works.

```
# handling.txt: the number of a car (menu, About), or * for all
62 power *1.2
*  grip  *1.1
62 p298  =35
```

`*` multiplies, `=` sets, a bare number is added. Names: `mass`, `power`, `top` (highest speed), `grip`, `brakes`, `steering` (lock), `gears`; any other number of the handling as `p` and its number (`../FORMATS.md`). `mass` and `grip` stand for several numbers, so they can only be multiplied. Other cars on the street get the changes too, as far as they use those numbers.

Of two mods with the same texture the later one in the alphabet wins; changes of driving add up. Do not pass on textures taken from the game or from other people's work.

**Tested:** two unit tests (`mods::tests`), and by hand one mod with 40 textures, twice the power and a place. **Missing:** models, sounds, cars of one's own, an order chosen by the user, a tool that writes the game's textures out to be changed.
