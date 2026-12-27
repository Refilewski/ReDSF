# The game's files: what is known

One place for findings about the file formats of Driver: San Francisco (PC 1.04). Each section says how sure it is:
**confirmed** (on the files themselves or in the running game), **from others** (someone else's documentation) or **guess**.

Parsers: `lib/driversf-forza` and `lib/worldlod` (both MIT) in Python, `engine/src/pack.rs`, `map.rs`, `cars.rs`, `media.rs` in Rust.
More documentation from others: `lib/driversf-forza/research/` (dngvehicles, handling, lua-api).

## Game and files (confirmed)

- The game is 1.04 according to `changelog.txt`; the exe has no version number of its own. `Driver.exe` differs from `Driver.exe.Backup` in two bytes: the LAA flag and the checksum.
- `Install/san_francisco.dngc` has been the original again since 2026-12-25 (a copy is in `_backup/oryginal-mapy/`). Before that it had the Shiny Roads gloss in 5 road textures.
- `media/Scripts*.fchunk`: 19 packages, 1598 compiled Lua 5.1 scripts (`LuaQ`): 1591 with 32-bit numbers, 7 (Tutorials) with 64-bit ones.

## Cars: `dngvehicles.sp`

Confirmed:
- 450 VEHC = 150 cars × 3 variants (full, interior, body), plus SSIC, DMWK, BINF. All 450 meshes read without an error and all indices fit their buffers.
- `GLOBAL_props*` is a coloured sheet of stickers with an alpha channel (`rs_alphablendenable`), not a one-channel texture.
- The car's collision body is a box from its file (record 0 in UPVH, the first of 5), narrower and shorter than the metal: Challenger ±0.93 m instead of 0.97.
- The kind and colour of each lamp are in a table of the car (UPVH).

From others (driversf-forza): block layout, paint shader formulas, ClearDay light constants, tone mapping and the colour filter, meaning of the VO3D parameters.

Guess: stickers are mixed as SRCALPHA / INVSRCALPHA.

## City: `san_francisco.dngc`

Confirmed:
- 533 MDXN, 1020 textures. The world is right-handed, in metres, Y up. North is -z. Mirrored, the signs would read backwards.
- Detail lists in the parts of a region (masks 2, 4, 8, 16, 6) add up, they do not replace each other: mask 2 is the trunk and branches of a tree, mask 6 its crown. Taking only one, as `Part.finest_lod` in `worldlod` does, loses 32 % of the triangles. Mask 1 is the stand-in for the distance.
- Facades: one 4096 × 4096 texture with 32 × 32 tiles. `POSITION.w` = x * 256 + y of the tile, 112 px inside with an 8 px border; UV repeats inside the tile.
- Light is baked in three ways:
  1. building details, in the vertex colour: x = sky, y = sun, z/w = normal, the sign of x = the sign of its Y axis;
  2. building blocks, in a 512 × 512 texture of the region: green = sky, alpha = sun;
  3. ground, seen from above, 528 × 528 for **600 m** (a 512 m cell and 44 m on each side): red = sky, green × 2 = sun with shadows. Ray-traced shadows agree with it in 97-99 %. The game lights flyovers without this map.
- Light of single objects comes from a table in GEBI: the offset is at 0x28, 32 bytes for each object with bit 23 in the second word of its record, +16 ambient, +20 sun (also confirmed in the running game).
- Bit 25 of the second word: the object has no light map (bollards, small things on the road). 51 of 51 objects with the bit, 0 of 42 without.
- Roads: texture * markings * 4, then lines on top (r = paint, g = gloss, b = coverage).
- 45 vertices of the first 9 cells have UV = inf in the file (0 is used instead); 28 meshes there have no light in the vertex colour.
- Leaves are flat and turned to the camera: POSITION = uv, angle, size; NORMAL.yzw = centre.
- Normals: walls 16-bit (octahedron), cars `v/127.5*pi - pi` for both angles.

From others (worldlod), used and in agreement with the picture: placing of objects in GEBI, position scale 1/64 m, the SCND grid of cells.

## Collisions

Confirmed (all 9 cells of the first version read to the last byte; `engine` reads the whole city):
- **GEPM** (solids): header `{u32 region, u32 0x10, u64 uid}`, then a PDL block as in car collisions. Model `{u32 size, u32 n*0x60, f32 radius, u32 flags}`, solid 0x60: 4×4 matrix, `{u32 0x60, u32 type, 0, 0}`, half sizes. Positions are from the middle of the cell.
- **GRTD** (surface): `{u32 size, u32 2000, u32 nodes, u32 rows, f32 min x, y, z, u32 24, 24, f32 21.33, 21.33}`, then u16 nodes and leaves of 64 B.
  - A grid of 24 × 24 fields of 21.33 m. `0x7fff` = empty. Bit `0x8000`: the field is halved, first in x, then in z and so on, children at `i + (v & 0x7fff)` and the next one. Any other value: the number of a leaf.
  - Leaf: byte 16 = size / 64, byte 17 = number of layers (1-6: the road under a flyover and the one on it), from byte 20 the starts of the layers (indices of 8 B).
  - Split node `{i8 positive, i8 negative, i16 a, b, c}`: sign of `a*u + b*v + c`, where u, v are the place 0-1 in the leaf. A positive jump leads to a node, a negative one to a plane.
  - Plane `{u16 a, u16 b, i16 d, u16 type}`: nx = (a/65535)^2 with the sign in bit 0 (1 = negative), nz the same; height = (-d/32 + nx*x + nz*z) / ny, x and z from the corner of the cell. d = 16000: nothing there.
  - Type 5 road, 21 pavement, 29 face of a kerb, 64 wall of a building (ny = 0.1).
- GEPM and GRTD complete each other. GEPM alone is not enough: many straight rows of houses have none.

Guess: type 1 in GEPM is a cylinder; names of the other types.

## Scripts: `*.fchunk`

- Confirmed: SCRR > SCRH (count), SCRC (12-byte records: offset, hash, unused), SCRS (LuaQ bytecode, one after another). The bytecode has names, paths and line numbers.
- Confirmed: `routedatae3files.lua` and `dailyupdatedisplay.lua` are missing from the packages. It does no harm.

## Skies, moods and distance (confirmed)

- `Install/skies.sp`: 18 domes, each a mesh of 149 points and two 2048 × 512 pictures, colour (DXT1) and brightness (8 bits). Light = (4 × colour × brightness)².
- Moods (`moods.lua`): each gives the light, sky, haze, exposure and the number of a colour table. The story is "Coma" (warm sepia), the time before the crash is "ClearDay", film challenges have their own. The list of 32 colour tables is in `Driver.exe` (0x9E42F0 in the file).
- `Install/MegaMesh.sp`: hills and sea around the city, scale ×100, middle (0,0,0), and two 2048² pictures of the whole city (colour and light of the distant ground), uv = xz * 9.3005954e-5 + 0.5.
- `common/shadows.lua`: 20 × 20 fields over the city (`lightOffsetsTable`). Shadows reach the value of the field + 75 m.
- `Media/SfxMisc.fchunk`: shaders and pictures of the effects. `SfxParticles.fchunk`: smoke. `Fonts.fchunk`: Agency FB.

## Another city next to the original

A hint by FenderBender from Discord "driver-chat" (2026-12-26). Confirmed in `Media/ScriptsLuaScripts.fchunk` (`configuration/configs.lua`, `configselector.lua`): the start configuration names its files:
`City` (`Install\san_francisco.dngc`), `CityAIData` (`Media\san_franciscoAI.fchunk`, 4.4 MB, road data for AI), `CityLockingPackage` (`Install\citylocking.sp`), `SpooledVehicles` (`Install\dngvehicles.sp`), `SkyPackage`, `Challenges` and others.
There is also an entry "City Art Dev" with a separate city, AI and locks; those files are not in the released game.
Guess, not checked in the game: a new `configEntry` is enough to make the game load its own city without replacing the original. For the engine, `san_franciscoAI.fchunk` is where the roads for traffic are.

## Newer findings by others

From xob0t/driversf-forza (MIT, v1.0.2 of 2026-12-25; our copy in `lib/` is from 6 December, cut down to the parsers and the notes about the game on 2026-12-27). Read on GitHub on 2026-12-26, nothing was downloaded. Counts were made on our files (150 cars).
- `research/handling.md`: the missing parts of the physics are already in `engine`. A correction: engine torque (p512) works in all cars, not in 23; the parameter only says which way the shaft turns.
- `research/damage.md`, `pdl.md`, `panel-playback.md`: damage, hinges, collision bodies of parts.
- `research/traffic.md` and `game/traffic_ai.py`: which cars drive on which road (`san_franciscoAI.fchunk`, section AIEX). They do not describe the course of the roads.
- Forks by Somemustangidunno: `driversf-forza-custom` (MIT) has `research/panel-state.md` (a part of the car: touched from 0.19 damage, hangs from 0.50, falls off from 0.54-0.80; one measurement by its author). `driversf-felony-scanner` (MIT) plays police radio; its recordings are from NFS, do not use them.

## Water (2026-12-27)

Confirmed on files and in the running game. Material program `water/sea_01`: `g_texDiffuseMap` is one picture of the bottom of the whole bay (uv = world xz * 9.3006e-5 + 0.5), `g_texNormalMap` and `g_texNormalMap2` are two maps of waves (uv = xz * 0.1 and xz * 0.006, direction in the channels G and A) that drift by (-0.02, 0.004) and (-0.0016, 0.0016) a second, `g_texCubeMap` holds the clouds it mirrors.
