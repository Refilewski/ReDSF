# Plan: the most that can be got out of the graphics

The user's wish of 2026-12-27: a list of ten subjects and a preset "Cinematic Ultra", pasted by the user, added to the plan. Here it is compared with the code, so that nothing is built twice.
**Read from the code on 2026-12-27; nothing here was measured or run.** Only Modern changes: Original and Console stay as they are. The direction from the list: our own way of drawing, good on AMD, not dependent on NVIDIA.

## Order

**Finished since this was written** (2026-12-27, state in `PICTURE.md`): steps 1, 4 (edges and frame generation of FSR 4; the network for noise measured worse than ours and is off) and 5 (not seen on a HDR screen), wind-blown leaves, wet paint, a part of the life in the city. **Between steps 1 and 2 comes sound** (the user, 2026-12-27; `TODO.md`). The rest follows the order of the pasted list: materials and geometry give more than more bounces of light.

| | Step | First thing to do | Size |
|---|---|---|---|
| 1 | Shadows from street lamps | rays to a few chosen lamps in `lamps()` (`common.glsl`), then the denoiser that is there | medium |
| 2 | Materials (PBR) | a roughness for each pixel and one formula of highlight for the whole city; now each material has the game's own powers (`spec` in `surface.glsl`). Start with asphalt and walls | large |
| 3 | Textures | `hd.py` has made 474 colour textures. Next: maps of roughness and normals from them, for what is close to the car | large, long work of the card |
| 4 | Denoiser and upscaler with a network | FSR 4.1.2 straight in Vulkan, see "AMD" below. **Needs the user's decision** | medium |
| 5 | HDR on the screen | `Surface::make` in `gpu.rs` takes only 8-bit formats; ask for HDR10 or scRGB, a curve of its own at the end of `post.comp`, brightness of the screen in the menu, instruments at a fixed brightness | medium |
| 6 | Geometry | real depth of walls and kerbs close to the car, from the heights that `relief.rs` already makes; rounded edges in the shader | large |
| 7 | Water and weather | drops that run down the paint and the glass, then light patterns under water, then waves from the car in a small moving square of water | medium each |
| 8 | Trees | wind first (below), then more leaves | small, then large |
| 9 | More bounces of light | measure first whether 8 differ from 3 at all (below) | small |

Life in the city (traffic, pedestrians, a driver, things that break, moving signs) is not a step here: it is in `TODO.md`.

**Small gaps found in the code, good for any free hour:**
- Leaves do not move in Modern: `city.vert` has wind only for Original. The movement for TAA (`was`) must get the same wind.
- Glowing signs shine on the street at night since 2026-12-28 (`sign_` in `trace.glsl`). The car's own lamps (`own()`) are still missing in `bounce.comp`.
- Rooms behind windows exist only at night: `room()` returns black by day.
- Rain wets the road; walls only get darker (`c*=.86`) and the car's paint does not change at all.

## The ten subjects: what there is and what is missing

| Subject | Already there | Missing |
|---|---|---|
| 1. Path tracing | 2 bounces in Ultra, 3 in Max; bounced light takes the colour of walls; lit windows give light | shadows of street lamps, more rays: now one for 2x2 pixels |
| 2. Materials | paint with flakes and clear coat, chrome, scratches from hits, used asphalt, film of water and puddles | true roughness and normals, fine scratches, wet walls (normals of dents: 2026-12-28) |
| 3. Interiors | rooms with walls, furniture, people, curtains and blinds (interior mapping) | rooms by day, movement, glass that bends the picture. Full geometry of rooms: not worth it, they are seen from a moving car |
| 4. Geometry | full detail of the game up to 900 m; parallax of walls, 22 cm | real edges, kerbs, bricks. Something like Nanite has no use yet: the game's models are simple, and it pays off only with much denser ones. Photogrammetry needs somebody's scans with a licence |
| 5. Water | waves shared with the physics, foam, wake, rings of rain, splash of a falling car, spray of wheels | drops on glass, caustics, waves pushed by the car, splash of a puddle |
| 6. Air | scattering in the atmosphere (`sky.rs`), volumetric clouds, sunset, shafts of sun, haze around lamps | glow of the city over a clear night. Since 2026-12-28: banks of fog that drift, when Mist or more is chosen (`banks()` in `common.glsl`), and time that passes by itself (`clock.rs`, a switch on the page of the weather) |
| 7. Picture | automatic exposure that also adapts by place, glow, depth of field (off by default), blur of each moving thing, lens flares, our own tone curve | HDR on the screen; AgX or ACES as one more curve to compare with ours; wide (anamorphic) flares |
| 8. Scaling and AI | own TAA with upscaling, own frame generation (one extra frame), DLSS 5 / OpenNR, FSR 4 only together with it | FSR 4 by itself, a denoiser with a network, more than one extra frame |
| 9. Trees | light through leaves, ray-traced shadows of trees | wind, denser crowns |
| 10. Life | nothing | see `TODO.md` |

## AMD

**FSR SDK 2.4** (28 October 2026). From AMD's own pages, read on 2026-12-27 through a search, not opened directly; nothing was downloaded or tried:

| Part | Vulkan | Needs |
|---|---|---|
| Upscaling 4.1.2 | **yes**, 1.2 or later, the same as in DirectX 12 | Radeon RX 6000 or newer, some Ryzen with Radeon graphics |
| Frame generation 4.0.2 | **yes**, the same | RX 9000, Windows 11. Frames paced by the driver: Adrenalin 26.10.1, with the scheduling of the graphics card by hardware turned on |
| Ray Regeneration 1.2.1, the counterpart of Ray Reconstruction | **no**, DirectX 12 only | RX 9000, Windows 11. New: it can clean ambient occlusion and occlusion of reflections by themselves |

- **What it means for step 4:** the upscaler first, straight in the engine. Then frame generation beside our own, compared with true frames as in `PICTURE.md`. The denoiser stays ours; Ray Regeneration only in a separate DirectX 12 program, as `nr.rs` does with DLSS 5 (that costs a transfer, about 3 ms there), or when AMD brings it to Vulkan.
- **Files:** only AMD's ready, signed DLLs may be used: `amd_fidelityfx_loader_vk.dll` and `amd_fidelityfx_upscaler_vk.dll`, and one for frame generation.
- **Not known:** whether the upscaler needs Adrenalin 26.10.1 (AMD's pages say both yes and no); the licence and whether the DLLs may go into our zip; which extensions of Vulkan it wants; whether it makes more than one extra frame.
- NVIDIA's Ray Reconstruction does not work on a Radeon.
- Sources: [the announcement](https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/) (sent by the user), [the SDK](https://gpuopen.com/amd-fsr-sdk/), [its manual](https://gpuopen.com/manuals/fsr_sdk/), [frame generation](https://gpuopen.com/amd-fsr-framegeneration/).
- **Allowed** since 2026-12-28: the user lets the engine use other people's libraries. Before the download: say its size and read the licence. When its DLLs may not be passed on, it becomes an extra like the folder `nr`: used when it is there.

## Preset "Cinematic Ultra"

For recordings it is there since 2026-12-29 as `quality=film` (`film.md`, "Film quality"); not in the menu, because it is no use for driving.

A level above Max (`QUALITY` and `with_quality` in `render.rs`), for pictures and films rather than for driving. Add it when steps 1 to 3 are done; before that it would hardly differ from Max.

| | Max now | The wish | Remarks |
|---|---|---|---|
| Bounces | 3 | 8-12 | by calculation the light after the third bounce is about 1 % of the whole where surfaces give back 30 %, and 6 % where they give back 50 %. Compare 3 and 8 with FLIP first; more rays for a pixel probably give more |
| Light, reflections, shadows | rays | rays | street lamps still without shadows |
| Ambient occlusion | part of the traced light | RTAO | a separate one would darken twice |
| Textures | 4 times larger | 4K-8K | memory of the card: 474 textures take 0.5-0.7 GB more |
| Geometry | of the game + parallax | like Nanite | step 6 |
| Water | rays, waves in the physics | rays + physics | step 7 |
| HDR | no | yes | step 5; a setting of the screen, not of the level |
| Edges | own TAA | a network | step 4 |
| Frame generation | 1 extra frame | several | each extra one is a guess: now 0.5-2.9 % of pixels are clearly wrong |
| Distance | full detail to 900 m, simple blocks beyond | the whole map | memory; not measured |
| Scale | 1.5 (since 2026-12-28) | 1.5 | it was 1.25 for a day; smaller scale was a part of going from 17.7 to 11.5 ms |

## For every step

Time of the card before and after (Modern, Max, 1440p; day 11.5 ms, rain at night 11.8), the scenes of `../compare/gallery.txt` that show it, `python ../compare/shots.py`, and the user's verdict before the next step. What costs much goes only into the highest levels.

## The list of technologies of 2027-01-01, against the code

The user pasted a list for an audit ("lista technologii do audytu, a nie bezwarunkowego wdrożenia"). Read from the code; nothing was measured for this.

| | |
|---|---|
| **There already** | own Vulkan, indirect draws with culling on the card and a depth pyramid, bindless, pipeline cache, times of the card, hardware ray tracing with compacted structures and our denoiser, FSR 4 with frame generation, MetalFX, DLSS, TAA, scaling that follows the time, levels of detail, compressed textures, parallax walls, HDR screen, atmosphere, volumetric clouds, fog, shafts, glow, depth of field, motion blur, flares, exposure, clear coat, scratches, dirt, wet asphalt, puddles, snow with tracks |
| **Done the same day** | light of cars and street lamps at night, shine of the lamps by roughness, `VK_EXT_memory_budget`, denser trees with wind, pollen and moths worked out on the card (`PICTURE.md`, "Night, trees and air of 2027-01-01"). Three points of the first audit were wrong, the code had them: shadows of street lamps (one ray to a lamp chosen by its share), roughness for each pixel (`maps.rs`) and compressed 4x textures (DXT, `hd.py`) |
| **Maybe** | XeSS, async compute, Tracy or RenderDoc as tools |
| **No use here** | ReSTIR DI: measured, the noise of the lamps is 0.15 of 255 against the mean of 250 frames at two places, so nothing would be seen; smoke moved to the card: there are at most 1100 pieces, rain and snow are there already; Nanite and mesh shaders (the game's shapes are simple), ECS, Rayon and SIMD (the processor needs about 1 ms a frame), link time optimisation (tried), NRD (tried, worse than ours) |
