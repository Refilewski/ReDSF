# Post-FX, tone map and sharpening (experimental)

Three optional additions to the picture, all off by default and each with its own section in `dsf_enhanced.ini`:

- `[PostFX]`: screen-space ambient occlusion (AO), one bounce of indirect light (GI) and reflections on wet or shiny ground (SSR). The helper that runs DLAA or FSR ([dlss5-dlaa.md](dlss5-dlaa.md)) draws them on the 3D scene, just before it anti-aliases it. Needs `[FSR] Enable=1` or `[DLAA] Enable=1`, and a helper that offers it.
- `[ToneMap]`: draws the game's tone map, the step that turns the bright HDR scene into the 8-bit picture, with another curve (ACES, AgX, Hable, Lottes and others). Any GPU, no helper.
- `[Sharpen]`: AMD's RCAS sharpening from FSR 1 on the finished picture, before the HUD is drawn, so the HUD stays as it was. Any GPU, no helper.

The order in a frame: the 3D scene, post-FX, DLAA or FSR, the game's bloom and the tone map, DLSS 5 (`Input=0`), sharpening, then the HUD.

## Hotkeys

| Key | Section | Does |
|---|---|---|
| F9 | `[PostFX] ToggleKey` | Post-FX off and on. |
| none | `[PostFX] DebugKey` | Steps through the debug views: off, AO, GI, SSR, normals, depth, sun shafts, contact shadows. |
| F8 | `[ToneMap] ToggleKey` | The game's own tone map and back. |
| F7 | `[Sharpen] ToggleKey` | Sharpening off and on. |
| F6 | `[Windows] ToggleKey` | Building windows flat and set back into the wall. |
| F4 | `[Grain] ToggleKey` | The game's film grain removed and back. |
| F3 | `[PostFX] CaptureKey` | Writes one frame's inputs to `dsf_enhanced\captures`, to tune the effects without the game (`dsf-dlss5-offscreen --replay`). |

They take the same key names as `[DLSS5] ToggleKey` and work only for what was enabled when the game started. The label in the corner follows `[DLSS5] ToggleIndicator`: "POSTFX ON", "TONEMAP OFF", "SHARPEN ON", "DEBUG AO". Yellow means on but not running this session; the log says why. If a new key is the same as another feature's, the log says so and one press toggles both.

Turning DLAA or FSR off with F11 keeps the post-FX running: the frame still goes to the helper, marked to skip the anti-aliasing. Jitter, `MipBias` and the MLAA skip stay off, as with the anti-aliasing off.

## Menu

`[Menu] Key` (Insert) opens a menu over the game; `Language=pl` writes it in Polish. Up and down choose a row, left and right change its strength or choice, Enter turns it on or off or applies it; Escape or the key again closes it. While it is open the game gets no key presses (DirectInput's `GetDeviceState` and `GetDeviceData` are detoured), until the menu's keys are let go.

- **Everything**: FSR (or DLAA), post-FX, sharpening, windows and the tone map off, and back as they were.
- **AO, relief, GI, SSR, sun shafts, contact shadows**: each on and off with its strength. The relief alone goes to the helper with AO at strength 0, which carries it.
- **Preview**: the debug views of `[PostFX] DebugKey`. **Solo**: one effect alone, whatever its own switch says.
- **NR strength**: the levels of `tools/start-gra.ps1` (0 is `Enabled=false`) in the `[DlssNr]` section of `OptiScaler.ini` beside `HelperPath`. Enter writes it (the file is copied first to `_backup\menu-<time>\` beside it, with `undo.ps1`) and starts the helper again, because OptiScaler reads its ini only when it starts: a second or two without FSR and post-FX.
- **Save to ini**: the switches and strengths of `[PostFX]` and `[Sharpen] Strength` into `dsf_enhanced.ini`, after a copy in `_backup\menu-<time>\`. A relief turned off is saved as `Relief=0`. The `Enable` keys stay. **Undo**: everything as the session started (not the NR level).

With the menu on, the game's sun is read from the start, so the menu can turn on effects the ini had off. Every change and, when the menu closes, all its values go to the log (`Menu: ...`).

## Settings

Changes need a game restart. Every key has a comment in the ini.

`[PostFX]`:

- `Enable=1` turns on what `AO`, `GI` and `SSR` (each `1` by default) select.
- `AOStrength` (0-2), `AORadius` (metres), `AOSunlitProtect` (0-1, how much sunlit surfaces are spared), `AOFullRes` (`1` is sharper and slower than the default half resolution).
- `GIStrength` (0-4), `GIRayLength` (metres), `GISaturation` (0-2), `GIFullRes`.
- `SSRStrength` (0-1), `SSRMaxDistance` (metres), `SSRGloss` (0-1, more is more mirror-like). Window glass and car paint reflect the street around them; roads and pavements are dry and do not. The mod marks those two in the scene's alpha (their pixel shaders get patched copies). Reflections fade out from 60 to 160 m, where the haze takes over, and a ray that finds nothing on screen leaves the game's own cube map reflection.
- `Relief` (0-2, 0 is off) reads the light and dark of a texture as height (grout and gaps low, tiles and frames high) and shades it: grooves darker, edges lit from above. `ReliefSize` is the size of the features in metres. It guesses: paint and dirt get some relief too, and hard steps such as shadow edges are left out. Roads and pavements get a quarter of it, glass and car paint none. It needs at least one of AO, GI and SSR on.
- `TemporalWeight` (0-0.98) is how much of the last frames the effects keep. `0` uses the helper's default.
- `SunShafts`: the sky around the sun lights the haze, and buildings, trees and poles cut beams out of it. It works with the sun on the screen or close to its edge. `SunShaftsStrength` (0-2), `SunShaftsHaze` (metres: how far away a surface gets most of the light; the player's car gets next to none), `SunShaftsTint` (0-1, how much of the sunlight's hue).
- `ContactShadows`: short shadows away from the sun where the game's shadow map ends too early. `ContactStrength` (0-1), `ContactLength` and `ContactThickness` (metres). What is already in a shadow is left alone, as far as its brightness tells.
- `SunRelief=1` gives AO and `Relief` the game's sun as well. With `0` they look as they do without it.
- The sun's direction and colour come from the game's lit pixel shaders (`s_LightDirectionalDirection`, `s_LightDirectionalColour`); the log says what was found ("the sun from frame").
- `Debug` shows one effect or input in place of the picture: 1 AO, 2 GI, 3 SSR, 4 normals, 5 depth, 6 sun shafts (x4), 7 contact shadows.

The game sends the helper its camera with every anti-aliased frame: position, the view and projection matrices relative to the camera (in double precision, so nothing loses precision 5 km from the city's origin), last frame's, near and far, the field of view and which way is up. It works all of that out from the game's view-projection matrix, the one DLAA already reads. The sun's direction isn't known and goes as unknown. When the matrix isn't valid, the frame goes without effects.

`[Grain]`:

- `Removal` (0-1) is how much of the film grain in the game's tone map goes. The default 0.9 leaves a tenth, which hides steps in the sky's gradient. The grain is a constant of the tone map's shader (`g_NoiseParams2`), changed for that one draw.

`[ToneMap]`:

- `Curve`: `game` (the game's own extended Reinhard), `aces` (default, Hill's fit), `agx`, `agx-punchy`, `hable` (Uncharted 2), `lottes` or `narkowicz` (the short ACES fit). Each is scaled so mid-tones come out as bright as the game's.
- `ExposureBias` (-4 to 4 stops) on top of the game's own exposure. `Saturation` (0-2) after the curve.
- `WhiteNormalize=1` (default) scales the curve to reach white where the game's does. `0` leaves it as published, with flatter highlights.
- `GameLutMix` (0-1) is how much of the game's colour grade (two 3D LUTs) is applied. Only the console look and PostProcess_Enable's shader have that grade; the game's own tone map has none. Empty: 1 with `Curve=game`, 0.5 with any other, since the LUTs were made for the game's curve.
- `Grain` (0-0.5) and `Vignette` (0-1): film grain, stronger in the shadows, and corner darkening, on top of the game's own (the graded shader keeps its grain and vignette). 0 is off.
- `Dither=1` adds one level of noise before the 8-bit picture, against banding in dark gradients.
- `OutputEncode=auto` encodes the output as the shader it replaces did: the game's own writes linear values, PostProcess_Enable's encodes sRGB. `0` never encodes, `1` always does. The log names the result on the `ToneMap: first frame` line.

The game's exposure, bloom, particles and constants feed the new shader as they fed the old one. There is no LUT of your own: the user LUT (`s8`) of the design draft was left out.

`[Sharpen]`:

- `Strength` in stops: 0 is the strongest, each step of 1 halves it. The default 0.35 suits most screens, 0.2-0.5 is the useful range.

## How the tone map is found

When the game creates a pixel shader, DSF Enhanced reads its constant table. The tone map has a known set of constants and textures on known registers: the game's own (shader 85C8C224) or the graded one with two LUTs, grain and a vignette (the console look DE0D9B5F, and PostProcess_Enable's 2F0359F4). Anything else, including a mod's tone map with other names, is left alone. The replacement for that layout and curve is compiled then (ps_3_0, with `d3dcompiler_47.dll`, which Windows ships), and drawn in its place whenever the game binds the original. If compiling fails, the log says so once and the game's own shader stays.

## Cost

Not measured in game yet. `[DLSS5] FrameTimeLog=1` adds a line every few seconds that says how many frames had post-FX, the tone map and sharpening, and what the sharpening took.

- The tone map replaces one full-screen pass with another. The new shaders are 92-203 instruction slots (AgX the most, the game's curve the fewest), a small cost for one pass.
- Sharpening is one copy of the frame and one full-screen pass of 66 instructions with 5 texture reads, plus a frame-sized texture of video memory (about 20 MB at 3440x1440).
- Post-FX runs in the helper, inside the anti-aliasing's round trip. Its cost depends on the resolution and on `AOFullRes` and `GIFullRes`; the helper's log has its timings.

## Known limitations

- Experimental and untested in game. The camera, the shaders and the tone map recognition are tested at build time (`tests/postfx_test.cpp`); the game was not run with them.
- Post-FX is screen-space only. What is off screen or hidden behind something casts no shadow, gives no light and shows in no reflection.
- Transparent surfaces (glass, water spray, smoke, particles) write no depth. AO, GI and SSR see what is behind them and shade the glass as if it were that surface.
- Only screens 16:9 or wider are supported. Narrower ones (16:10, 4:3) are not.
- Near and far come from a single-precision matrix. Kilometres from the city's origin they come out about 0.1% off (measured on synthetic matrices), too little for the effects to show.
- Split screen: DLAA and FSR stay off there, and post-FX with them. The tone map and sharpening apply to the whole picture.
- `[Windows]` moves only the picture of the window: depth and motion vectors stay the flat wall's, so AO, GI and SSR do not see the recess. It finds glass by the alpha of the facade texture, so other shiny parts of a facade can sink in too.
- `[Windows] Relief` needs `dsf_enhanced\facade_height.dds`, made from the game's facade texture by `mod/tools/wypuklosci.py`. Heights are guessed from the drawing, so a stain can stand out a little. The outline of a building stays straight.
- The tone map only replaces the three shaders above. Another mod's tone map is left as it is.
- Sharpening needs the frame before the HUD to be an 8-bit target at the game's resolution. If it isn't, the frame is not sharpened and the log says why (the first three times, then every 1000th).
- A helper without post-FX support keeps DLAA and FSR as before; the log says "FRAME_PARAMS no" and post-FX stays off.

## AMD GPUs

- DLSS (DLAA, DLSS 5) is NVIDIA-only. On AMD, use `[FSR] Enable=1`; post-FX works with it.
- For frame generation use AFMF 2 (AMD Fluid Motion Frames) in AMD Software: Adrenalin Edition. It works on the finished picture, so it needs nothing from the game. This plugin has no frame generation of its own.
- The tone map and sharpening work on any GPU.

## License

The RCAS shader in `src/postfx_shaders.h` is ported from AMD's FidelityFX FSR 1 (`FsrRcasF`), MIT licensed, with AMD's copyright notice kept above it. The tone map curves are written from the published formulas (Hill's and Narkowicz's ACES fits, Sobotka's AgX, Hable's Uncharted 2 curve, Lottes' 2016 curve).
