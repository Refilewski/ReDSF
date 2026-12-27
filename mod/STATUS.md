# State of the graphics work

**The mods in the game are OFF since 2026-12-26 17:38** (the user's request: the clean game as the reference for rebase). Put aside: `winmm.dll`, `dsf_enhanced.asi`, `DriverNGHook.asi`, DXVK (`d3d9.dll`, `dxvk.conf`) and `SfxMisc.fchunk` from "PostProcess Enable".
Back on: `GAME\_backup\bez-modow-2026-12-26-173844\undo.ps1` with the game closed. Until then the choice in `START-GAME.bat` changes nothing.
Windows key: one byte of `Driver.exe` is changed (0x455EF3: 14 → 04, without DISCL_NOWINKEY, the same as the mod's `AllowWindowsKey`); copy and undo in `GAME\_backup\klawisz-windows-2026-12-26-174346\`. It does not disturb the mod. The user: "it works".

**Last installation: 2026-12-25 18:31 (`tekstury-etap2`)**: the mod with a memory limit for textures and 90 new 4x textures. **Test in the game 18:36, the user after switching F5 many times: "I see no changes".** Log: 53 replacements in use, 457 MB, `failed 0`, the city complete, about 46 FPS with NR 6. Undo: `GAME\_backup\tekstury-etap2-2026-12-25-183157\undo.ps1`.

Before that, 18:04 (`poprawki-obrazu`, only the mod and ini): repaired stretched walls and weaker reflections. **Test 18:13-18:16, the user: "The picture is good"** (in general, not about single effects). It costs no visible FPS: 38-42 FPS with NR 6, 120 (the limit) with NR 0. NR 6 is the user's choice, do not change it.
NR 6 cools the road (R−B 7 instead of 22), makes navy paint almost black and the rear window milky; that is NR, not post-FX.
**There is no F3 frame from the game yet**, so it is not checked that only building glass and paint reflect in the real game. F3 shows `FRAME SAVED` and leaves `Capture:` in the log.

**Next step:** ask the user whether textures are finished (the question was not answered) and whether to do light: shadows, GI, haze, so that the change is visible while driving, in the warm mood. Nothing is in progress.
My advice: no textures for the other districts. The card uses the 4x and 2x levels only up close (estimate: trees and cars below about 15 m, fences and walls below about 20-25 m, full 4x from about 3-6 m), so from behind the car there is almost no difference.
Order of work (user, 2026-12-25): grain, then AO, GI and reflections, textures at the very end.

## What is installed

| Effect | Setting | State |
|---|---|---|
| FSR 4.1.2 + NR | level 6 (user) | works; F11 |
| Less grain | `[Grain] Removal=0.9`; F4 | the sky is smooth in a picture (fine contrast 0.005 instead of 0.017, together with FSR) |
| AO + relief | `AOStrength=1.1`, `Relief=1.2` | at 1.3 the user: "much better"; the new, more exact version is not checked in the game |
| Reflections (SSR) | `0.5`, `SSRGloss=0.3` | weakened from 0.8 and 0.5. Only building glass and paint. Roads and pavements reflect nothing: the user does not want a "plastic", wet floor |
| Facades with depth | `[Windows] Relief=1.0`, `Depth=0.10`; F6 | frames, sills, cornices, boards and joints; repair of stretched walls |
| GI | `0.8`, rays 12 m, saturation 1.2 | a new setting (was 0.5 and 6 m), warmer bounced light |
| Sun shafts | `SunShaftsStrength=0.25` | installed; in normal driving they do not come on: the sun is 49.5° high, the picture reaches about 23° |
| Sun shadow maps | `ShadowMapSize=4096` (was 3072) | installed, no verdict |
| Contact shadows | `ContactStrength=0.35` | repaired 2026-12-11 (only on the ground, no lines on cars), no verdict |
| Colours | Post Enabled 1.5, own tone mapper off | ACES spoiled the mood |
| Road gloss | the original map file | Shiny Roads 0.4 undone |
| RCAS sharpening | `[Sharpen]` | works |
| Menu | Insert | works while driving: changing NR 6 → 0 → 6 takes about 1 s |

F9 switches all post-FX. Before judging the picture check `[DlssNr]` in `opennr-test\OptiScaler.ini`, because the user changes the strength.
Speed at 1440p: without FSR and NR about 120 FPS, with the "klimat" NR and post-FX about 65. NR with three passes: about 28 FPS, grain, hard contrast and dark pedestrians; that is NR, not post-FX.

## Reflections, relief and GI

- Three things made the road wet: SSR working only on horizontal surfaces, the gloss of Shiny Roads, and relief 1.2 on the grain of the asphalt. Now relief from post-FX has a quarter of its strength on the ground and none on glass and paint.
- **A mark in the scene's alpha**: the game's opaque shaders write 1 − z/w there (always > 0), and nobody reads it after the scene. The mod writes: below 0 = reflects (building glass, paint), 0 = car glass. Car glass no longer gets AO, GI or shadows from the inside.
- **Height map** of the facade atlas: `tools/facade-relief.py` guesses it from the drawing of the tiles, result `GAME\dsf_enhanced\facade_height.dds` (44 MB). It covers all 55 shaders of the atlas, also walls without glass. The outline of a building stays straight; on small things the relief almost disappears.
- **Stripes on the sides of bay windows are the game's data**: about 1 % of the wall area has one column of a tile over its whole width. A prologue in `window_parallax.h` carries the texture further along the wall there (±0.04 of a tile, there and back) when its neighbour looks similar; otherwise it stays as in the game (about a quarter of such walls). Works up to 60 m.
  The place on the wall comes from the camera relative to the object (PS constant c63, `WpSetEye`). Checked: a wooden house (x -2399, z 1099) on the map, and in the `--gpu` test the pattern does not swim when the camera moves.
- From about 2 m and at a sharp angle the edges of window frames are jagged (seen on frames from the map, not checked in the game).
- On frames from the map (4 places, 1440p) the mean brightness is −1.8 to −3.0 % against the game without effects.

## Grain, AO and tools

- The game's tone map adds the grain (PS `2F0359F4`, constant `g_NoiseParams2.x` = 0.25) and RCAS strengthens it. The mod lowers that constant for that draw; a tenth stays, so that the sky has no bands.
- AO: 16 steps in 2 directions, about 0.5 ms at 1440p. Its history is limited to the surroundings in the present frame, so there are no trails behind the car (checked on a drive from the map, about 110 km/h).
- **Saving a frame**: F3 in the game writes colour, depth, motion and camera to `GAME\dsf_enhanced\captures`. Tuning without the game:
  `mod\build\helper\dsf-dlss5-offscreen.exe --replay <file> --out <folder> [--effects 0x7] [--param gi.0=0.8]`. It also prints how much of the picture reflects and how much is car glass (on the map about 15-18 % and 2 %).

## To check in the game when there is a chance

- Menu: do the arrows steer the car.
- GI: mood, trails of light behind cars. Too bright: 0.5.
- Facades: too strong: `Relief=0.6`. A hitch when a street loads for the first time may come from the height map (`height map loaded` in the log gives the time).
- Contact shadows: are the black lines gone. In trouble switch them off.
- Before judging the picture look for `1746 shaders patched (873 …)` in the log. **The city loaded incompletely once** (18:08): no road, pavement or sky. The game had made 634 vertex shaders instead of 873; starting the same version again helped. Cause unknown.

## HD textures

The mod dumps the game's textures, an AI upscaler enlarges the chosen ones, the mod replaces them while running by a hash of the contents. The game's files are not touched.

- Facade atlas: 4096x4096 DXT5 in `san_francisco.dngc` (offset 0xE3B060), tiles of 128 px (the middle 112 wraps, 8 px of border on each side), alpha = glass mask of windows.
- Scene textures are in the MANAGED pool, almost all DXT1/DXT5, written through LockRect. Loading the city makes new objects but addresses repeat: drop a replacement in `TexNoteCreate`.
- A dump from 3 min of driving (310 files, some districts): `GAME\dsf_enhanced\texture_dump`; `Dump` in the ini is off.
- Which is which (the hash is the start of the file name): lists in `tools/hd-textures.py`.
- **Do not enlarge**: 528x528 DXT1 (baked light and shadow from above), white 512 DXT5 with black spots (baked AO of buildings), blue and green ones (normals, masks), grass 349B9D97, ground 219896C2 and DC873A63 (AI draws a grid on grass).
- **First set, 20 textures** (works in the game): 6 of asphalt, 13 of pavements, the facade atlas at 16384x16384. 416 MB, free address space 2029 MB, 120 FPS (the limit) with F5 and without. Sharpness from AI, brightness from the original, colour from the original only blurred. Single frames up to 125 ms while the city loads, cause not separated. Back to 2x: `GAME\_backup\tekstury-4x-2026-12-25-164109\undo.ps1`.
- A file has the 4x and 2x levels, smaller mipmaps are copies from the game. 4 MB a frame go to the card, one file at a time (the atlas takes about 80 frames).
- **Second set, 90 textures** (installed 18:31): walls and containers, ground and rocks, fences, hedges, trees, 27 atlases of cars. The mean colour changes by 0.62/255 at most. 114 files in all, 613 MB. 18 of the 90 were looked at, the rest only measured. Fences with a crossbar and the grate have half the strength of AI. Comparisons in `zrzuty\tekstury-etap2` (only on the disk).
- `[Textures] MaxMB=1024`: when there is no room, replacements not seen for 600 frames go first. Below 500 MB of free address space no new ones are loaded.
- Do not run the upscaler together with the game or the tests: once Real-ESRGAN stopped and the tests failed.
- The user (2026-12-25): "just everything one after another", **does not want to drive through districts**. For the others: textures from `san_francisco.dngc` without driving, if the hash can be worked out from the file (not checked).

## Open

- Where the limit of 120 FPS comes from is not known.
- The OpenNR DLLs are unsigned and were not checked for safety.
- `bad_module_info` in the Windows log when the game closes was already there on 2026-12-08; it is not from the mod.

## Undoing (close the game first)

- The last change: `undo.ps1` in the newest `GAME\_backup\<label>-<date>\`.
- NR only: `GAME\_backup\opennr-2026-12-07\undo.ps1`. Everything: `GAME\_backup\restore-all.ps1`.
