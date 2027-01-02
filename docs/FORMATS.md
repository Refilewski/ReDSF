# The game's files: what is known

One place for findings about the file formats of Driver: San Francisco (PC 1.04). Each section says how sure it is:
**confirmed** (on the files themselves or in the running game), **from others** (someone else's documentation) or **guess**.

Parsers: `lib/driversf-forza` and `lib/worldlod` (both MIT) in Python, `engine/src/pack.rs`, `map.rs`, `cars.rs`, `media.rs` in Rust.
More documentation from others: `lib/driversf-forza/research/` (dngvehicles, handling, lua-api).

**Contents** (read the chapter you need, not the file): [Game and files](#game-and-files-confirmed) · [Cars: dngvehicles.sp](#cars-dngvehiclessp) · [City: san_francisco.dngc](#city-san_franciscodngc) · [Collisions](#collisions) · [Effects: Media/SfxParticles.fchunk](#effects-mediasfxparticlesfchunk-read-on-2026-12-28) · [Props: what falls over](#props-what-falls-over-confirmed-on-the-files-2026-12-27) · [Scripts: *.fchunk](#scripts-fchunk) · [The save: autosave.dat](#the-save-autosavedat-2026-12-28) · [Texts: Locale/<language>/global.fchunk](#texts-localelanguageglobalfchunk-2026-12-28) · [Subtitles: Locale/<language>/subtitles.astd](#subtitles-localelanguagesubtitlesastd-2026-12-28) · [Skies, moods and distance](#skies-moods-and-distance-confirmed) · [Another city next to the original](#another-city-next-to-the-original) · [Newer findings by others](#newer-findings-by-others) · [Sounds](#sounds-2026-12-27) · [Roads for traffic](#roads-for-traffic-2026-12-27) · [Particles](#particles-2026-12-28) · [People](#people-2026-12-27) · [Animations](#animations-2026-12-28) · [Interface: media/GUI_*.fchunk](#interface-mediagui_fchunk-2026-12-28) · [Cutscenes: Install/cutscenes.sp](#cutscenes-installcutscenessp-2026-12-29) · [Cards of the cars: Install/gui.sp](#cards-of-the-cars-installguisp-confirmed-2026-12-28) · [Signs of a film token: media/NonCityGadgets.fchunk](#signs-of-a-film-token-medianoncitygadgetsfchunk-2026-12-29) · [Streets of the minimap: media/NonCityGadgets.fchunk](#streets-of-the-minimap-medianoncitygadgetsfchunk-2026-12-28) · [Water](#water-2026-12-27) · [Cars of mods: mods/<name>/cars/<name>.car](#cars-of-mods-modsnamecarsnamecar-ours-2026-12-29)

## Game and files (confirmed)

- The game is 1.04 according to `changelog.txt`; the exe has no version number of its own. `Driver.exe` differs from `Driver.exe.Backup` in three bytes: the LAA flag (0x56 in the file), the checksum (0x98) and 0x455EF3, where the game asks Windows to switch off the Windows key (corrected 2026-12-28).
- It is a clean 1.04 (2026-12-28): every file of the official patch 1.04 is the same byte for byte, and `Driver.exe.Backup` has the code of the patch's signed program; only its header is shorter and the signature is gone. The patches 1.02, 1.03 and 1.04 hold whole original files, so older programs can be compared.
- `Install/san_francisco.dngc` has been the original again since 2026-12-25 (a copy is in `_backup/oryginal-mapy/`). Before that it had the Shiny Roads gloss in 5 road textures.
- `common/fmv`: Bink films. `cinematics` (48; most have an alpha channel: they lie over a cutscene, and where they are transparent the game draws the scene itself, "Cutscenes"), `pips` (102 small pictures of people talking, `uid<mission>_pip<number>.bik`), `previews` (`uid<mission>_mpr01.bik`). From the forum: some are left from an early version, with other voices, an older Tanner and missions that were cut (a tanker, a fire engine, an ambulance); not watched.
- `Input/0x<maker>/0x<product>`: the settings of each steering wheel that the game knows (`ControlSet3.txt`, `ForceFeedback.ini` and three more; the numbers are those of USB). A wheel without a folder is not known; people added the G29 (`0x046d/0xc24f`) and the G920 (`0xc262`) by copying one.
- `media/InputControlSet1.txt` (keyboard), `InputControlSet2.txt` (pad) and the defaults `defaultInputControlSet1.txt` to `3.txt`: which key does what; form and meaning: `CONTROLS.md`. Confirmed on the files.
- `media/Scripts*.fchunk`: 19 packages, 1598 compiled Lua 5.1 scripts (`LuaQ`): 1591 with 32-bit numbers, 7 (Tutorials) with 64-bit ones.

## Cars: `dngvehicles.sp`

Confirmed:
- 450 VEHC = 150 cars × 3 variants (full, interior, body), plus SSIC, DMWK, BINF. All 450 meshes read without an error and all indices fit their buffers.
- `GLOBAL_props*` is a coloured sheet of stickers with an alpha channel (`rs_alphablendenable`), not a one-channel texture.
- The car's collision body is a box from its file (record 0 in UPVH, the first of 5), narrower and shorter than the metal: Challenger ±0.93 m instead of 0.97.
- The kind and colour of each lamp are in a table of the car (UPVH).

From others (driversf-forza): block layout, paint shader formulas, ClearDay light constants, tone mapping and the colour filter, meaning of the VO3D parameters.

Guess: stickers are mixed as SRCALPHA / INVSRCALPHA.

The paint of one car: `g_vec3TintColour2` and `g_vec3TintColour3` of its material, three floats each. The mod Yellow Tanner Car changes these two in one place of the file and nothing else (compared byte by byte, 2026-12-28).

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
- The alpha of the asphalt textures is probably their gloss: the mod Shiny Roads raises it in four of them (mean 2-10 to 14-29 of 255), leaves their colours alone and changes nothing else in the file (compared byte by byte, 2026-12-28; the shader was not read).
- 45 vertices of the first 9 cells have UV = inf in the file (0 is used instead); 28 meshes there have no light in the vertex colour.
- Leaves are flat and turned to the camera: POSITION = uv, angle, size; NORMAL.yzw = centre.
- Normals: walls 16-bit (octahedron), cars `v/127.5*pi - pi` for both angles.

From others (worldlod), used and in agreement with the picture: placing of objects in GEBI, position scale 1/64 m, the SCND grid of cells.

## Collisions

Confirmed (all 9 cells of the first version read to the last byte; `engine` reads the whole city):
- **GEPM** (solids): header `{u32 region, u32 0x10, u64 uid}`, then a PDL block as in car collisions. Model `{u32 size, u32 n*0x60, f32 radius, u32 flags}`, solid 0x60: 4×4 matrix, `{u32 0x60, u32 type, 0, 0}`, half sizes. Positions are from the middle of the cell.
  - **Several solids in one shape: the first one only encloses the others** and is not solid itself (2026-12-30, confirmed on all 33 746 shapes, 239 of them with several). The u32 after the radius is the number of solids; in shapes of one solid it is often another number.
  - **Type** (its lower byte): 0 a box, **1 a cylinder along its own y: half its height, then its radius**, the third number 0. Confirmed: only so do the enclosing boxes fit. The upper byte is the material.
- **JNR!** (which thing has which shape; 2026-12-30, confirmed on all cells, no pair without its thing): `{u32 2, u32 end, u32 where the tree begins, u32 pairs, ...}`, a tree of fields, then before `end - 8` the pairs `{u32 place, u32 number of the thing in GEBI}`, then FFFE. Bit 24 of the place: a shape of the cell's own GEPM, otherwise of the common one in GEGR (place + 0x20).
  38 465 pairs lead to the common shapes; 3881 of them (2048 models) are things that cannot be knocked over: metal ramps, steps, containers, signs over the freeway. Until 2026-12-30 the engine did not know the block and drove through all of them. The running game answers the rays of the wheels with these shapes: `rebase/compare/plays/ramp.play`.
- **GRTD** (surface): `{u32 size, u32 2000, u32 nodes, u32 rows, f32 min x, y, z, u32 24, 24, f32 21.33, 21.33}`, then u16 nodes and leaves of 64 B.
  - A grid of 24 × 24 fields of 21.33 m. `0x7fff` = empty. Bit `0x8000`: the field is halved, first in x, then in z and so on, children at `i + (v & 0x7fff)` and the next one. Any other value: the number of a leaf.
  - Leaf: byte 16 = size / 64, byte 17 = number of layers (1-6: the road under a flyover and the one on it), from byte 20 the starts of the layers (indices of 8 B).
  - Split node `{i8 positive, i8 negative, i16 a, b, c}`: sign of `a*u + b*v + c`, where u, v are the place 0-1 in the leaf. A positive jump leads to a node, a negative one to a plane.
  - Plane `{u16 a, u16 b, i16 d, u16 type}`: nx = (a/65535)^2 with the sign in bit 0 (1 = negative), nz the same; height = (-d/32 + nx*x + nz*z) / ny, x and z from the corner of the cell. d = 16000: nothing there.
  - Type 5 road, 21 pavement, 29 face of a kerb, 64 wall of a building (ny = 0.1).
- GEPM and GRTD complete each other. GEPM alone is not enough: many straight rows of houses have none.

Guess: names of the other types.

## Effects: `Media/SfxParticles.fchunk` (read on 2026-12-28)

- 218 effects (sparks, dust, glass, papers, water, explosions). Each is a list of records without gaps: key (u32, a hash of a name we do not know), length (u32), data. The first key 0xD1A0464F, length 21, is the name, cut off after 20 letters: `Collision_Car_Sparks` stands there twice, the second one is `..._SparksStreaks`. Confirmed on all of them.
- A picture is found by its id (u64), which stands 16 bytes before its `DDS `; the same id is in the record 0x9F43D599.
- What the keys mean: under "Particles" below. What a file does not say has the program's own value (0x519CF0: 100 bits a second, moments at 0, 0.33, 0.66 and 1, no collisions, no light, hard edges); two moments are never closer than 0.01 (0x519C10). Read by `effects.rs`.
- The events of a crash, their effects and how much each throws: `tasks/crash.md` (2026-12-31).
- An event (a number, a hash) starts one effect or several. The street uses 37 events, which are 113 effects with 28 pictures.
- For the streaks: life 0.04 ± 0.02 s, speed (0, 50 falling to 10, 30) ± (50 falling to 15, 15, 15); 0xA377013F = 0.1 is how long the trail stays, 0x6083922A = 0.03 the gap between its dots. In the film such a streak is there for one picture in fifteen a second, as it should be.

### How a bit flies (read in `Driver.exe`, 2026-12-29; not measured in the running game)

`debris.rs`, `shaders/debris.*`. Seen first by naymapl (pull request 4); read again and written anew here.

- **When:** a source counts time x rate and lets out the rounded number, the rest stays as a debt; the first bit comes at once (0xBE1BD0, 0xBDA5C0). It stops at the end of its life.
- **Where to:** z of the source points along the blow, y as far up as that allows (0xBA8240). Place, speed and pull of the file are turned with it, the speed of what was hit is added.
- **How:** speed, pull and drag at every step (0xBDC4C0). Those that collide are thrown back from the ground by their bounce and lie still when they are slow (0xBDC990, 0xBDC090). A second way of reckoning (0xBDA670) collides with the whole city; few effects ask for it, ours treats it like the first.
- **How it looks** (its shader `basicParticles`): one piece of luck from -1 to 1 for all that varies in a bit; it also picks the row of the picture. The corners lie on a circle as wide as the size, so half a side is 0.707 of it. Two pictures of a row are blended. Ordinary covering, nothing is added to the light. Bits stand half their size nearer to the eye.
- **Ours:** the soft edge over 0.45 m, at most 6000 bits, and only the ground stops them, not walls.

### What a thing throws: `ASRD` in `san_francisco.dngc`, GEGR/NONR (2026-12-29, confirmed on the file)

- Number of rows at 4; from 0x10 rows of 16 bytes: model (u64), number of entries (u32), where they begin, counted from the row (u32). 246 rows.
- An entry begins with a place in 7 bytes (0x4892B0: steps of 1/22 m, 1/13 m for the height; with bit 3 of the seventh byte all three in steps of 1/42 m); the upper six bits of the eighth byte are its kind. Kind 4 has 20 bytes and is not read. Kind 5 has 32: event at 8, a turn in 4 bytes at 12 (0xBA8AD0; its z is the way the source looks), what starts it at 24 (2: a blow, 8: it moves with the thing), how hard at 28 (0, 1, 2).
- 299 entries answer to a blow, 254 of them take half of the thing's speed along.
- **How hard a blow is** (0x58CFE0): 10 x v x M / (M + m), v in m/s, M the car, m the thing. Up to 66.7 light, up to 133.3 middling, above it hard. An entry answers to its own step only. The pieces of a broken thing throw nothing.
- **How heavy** a thing is for that: `PROP`, the byte at 0x63 of its 0x70 bytes: 0 is 10 kg, 1 is 300, 2 is 1000, 3 means a number of its own at 0x54. 118 things have 10 kg, 19 have 300, 18 have 1000.

## Props: what falls over (confirmed on the files, 2026-12-27)

- `Driver.exe` holds a list of 178 models (0xF333D0, 8 bytes each) and beside it their kinds (0xF33960, a hash each); read by 0x82C380.
- `san_francisco.dngc`, GEGR/NONR: **`PROP`** lists 155 of them. Header: number at 4. From 0x60, 0x70 bytes each: model (u64), three moments of inertia for a mass of 1, 5.0, at 24 the place of its shape in **`GEPM`** beside it (from 0x20 on), then counts. How heavy each is: "What a thing throws" above.
  **What they break into** (2026-12-28, confirmed: every model is there and the pieces fit together again). The header has 155 and then the places of five tables: 0x20, 0x43F0, 0x47E0, 0xC580, 0xC940. A thing's 0x70 bytes begin with its matrix, 0x40 before the model; from the model on: at 28 (u16) its first piece, at 32 (u8) how many.
  At 0x47E0 335 pieces, 0x60 bytes each: matrix (rows are axes, the last one the place in the thing), at 0x40 the model, at 0x48 its shape in GEPM, at 0x54 the kind: 1 stays in the ground, 2 light bits, 3 solid ones (the names are ours). 0x43F0: 9 more things. 0xC580: 30 places of 32 bytes, perhaps where water and light come from (guess). 0xC940: moments of inertia of the pieces.
- **When they stand again** (2026-12-28, read in `Driver.exe`, not measured in the running game): each loaded square of the city has 0x204 bytes of bits, one a thing, set when it breaks (0x582D40) and cleared only when the square is loaded (0x582C70) or by the script function `simulation.resetLevel` (0x583120; used by the challenges and the preview of cars). No clock and no distance of its own.
  The head of the grid in `san_francisco.dngc` (at 0x1FB70080; confirmed: size 512.0 at 8, 29 x 29 at 0x22) has at 0x21 the number of squares held at once: **18**. Their order is the time to get there at 160 mph (71.5 m/s), the first 200 m free (0x59EE00); wanted are those up to 2.51 squares away (0x5A4830), and the last in the order gives its place only to a nearer one (0x5A2F50).
- Upper byte of a shape's type = the material, by the table of names at 0xF2F6D4 (1 Concrete, 3 Grass, 4 Mud, 5 Tarmac, 7 Gravel, 9 Car, 13 Chainlink_Fence, 20 Cardboard, 31 Metal_Solid, 36 Metal_Bollard_Solid, 41 Plastic_Solid, 49 Concrete_Smash, 54 Metal_ManholeCover, 55 Grass_HayBales ...). 1 << material is the mask in `WWiseCollisions.fchunk`.
- That table disagrees with the names of the ground under "Sounds" (gravel 2 and 3, grass 4 and 7): those were guesses. The sounds themselves follow the game's switches.

## Scripts: `*.fchunk`

- Confirmed: SCRR > SCRH (count), SCRC (12-byte records: offset, hash, unused), SCRS (LuaQ bytecode, one after another). The bytecode has names, paths and line numbers.
- Confirmed: `routedatae3files.lua` and `dailyupdatedisplay.lua` are missing from the packages. It does no harm.

## The save: `autosave.dat` (2026-12-28)

`Documents/Ubisoft/Driver San Francisco/.../savegames/autosave.dat`, 19 704 bytes, not encrypted, no checksum. It is a copy of the middle of the game's object `profile` (game+0x36C): **place in the file = place in `profile` - 0xA4**. `missions/save.py` reads it and compares two. Confirmed in the program and on two saves; what is marked * only in the program.

| From | What |
|---|---|
| 0x0, 0x10, 0x18, 0x20, 0xA4, 0x1B00, 0x4764, 0x4B6C, 0x4CA0, 0x4CEC | the word 0x278A106F before each section. The game refuses the file when one is wrong |
| 0x4 | spoken language*, language of the texts*, then bits: 0 miles, 1 subtitles, 2, 5 and 6 explanations of the garage already shown |
| 0x14 | four volumes in percent |
| 0x24 | controls of two players, 0x40 bytes each: kind of device*, whether the pad shakes*, numbers of the wheel* |
| 0xA8 | progress: willpower, +0x14 chapter, +0x18 progression |
| 0xE0 | pairs (id, bits), an empty one has the id -1: 304 cars, then 10 garages (0xA60), 30 abilities (0xAB0; id = 3 * ability + level), 180 missions (0xBA0), 80 dares (0x1140), 100 challenges (0x13C0), 130 tokens (0x16E0) |
| 0x1B04 | statistics; the names and places of 67 numbers (with the progress above) are in `save.py`, taken from the functions behind `ProfileSettings.Get...` |
| 0x1FE4, 0x200C, 0x205C | one bit for each car id: ever unlocked, driven, driven in Take a Ride (from driversf-forza, MIT, and the same in the program) |
| 0x26E0 | ids of the cars owned, in the order they were bought |
| 0x4CF0, 0x4CF4 | version 1, sensitivity of the mouse. A file 4 bytes shorter, without the mouse, is taken too* |

Bits of a car, garage or ability: 0 unlocked, 1 owned, 2 new. Missions and challenges: 0 unlocked, 1 owned, 2 attempted, 3 completed, 4 new. Dares: 0 unlocked, 1 completed, 2 new. Not read: 0x4768 (0x404 bytes), 0x4B70 (0x12E bytes), 0x4CA4 (0x48 bytes); the first two are empty in both saves.

## Texts: `Locale/<language>/global.fchunk` (2026-12-28)

SPOO/NONR/SLRR: `SLRC` is a list of (offset, number), `SLRS` the texts in UTF-16, each ending with 0. Confirmed on the files: twelve languages, 4537 texts in each. The interface writes `ID:<number>` where a text belongs. The font "Agency FB 30pt" in `media/Fonts.fchunk` has 819 letters, among them Polish and Cyrillic ones. Only English, French, German, Italian, Polish, Russian and Spanish have voices (`Sounds`).

## Subtitles: `Locale/<language>/subtitles.astd` (2026-12-28)

The layout is from the user's own tool for this file; checked on all ten languages, 26 708 entries each, without one exception.
- **Header**: u32 how many entries, 32 characters for the font ("Agency FB 30pt"), 0.5 (unknown). From 0x28 a list sorted by id: u32 id, u32 place in the file. The first entry is at 0x34800.
- **An entry** takes a multiple of 0x800 bytes, the rest is zeros: f32 (0.43 in nearly all, unknown), u32 how many groups (3, rarely 4 or 5). A group: f32 (0.5-0.8, unknown), u32 how many lines, then for each line f32 beginning and f32 end in seconds (0 and -1: as long as the voice), four bytes of colour, u32 place of the text from the beginning of the entry. The texts follow, UTF-16, each ended with 0.
- The small ids go up in steps of a few, the last ones look like hashes: what gives the id is not known. `Driver.exe` opens the file in 0x496370; `subtitles` (game+0x1E8) shows them.

## Skies, moods and distance (confirmed)

- `Install/skies.sp`: 18 domes, each a mesh of 149 points and two 2048 × 512 pictures, colour (DXT1) and brightness (8 bits). Light = (4 × colour × brightness)².
- Moods (`moods.lua`): each gives the light, sky, haze, exposure and the number of a colour table. The story is "Coma" (warm sepia), the time before the crash is "ClearDay", film challenges have their own. The list of 32 colour tables is in `Driver.exe` (0x9E42F0 in the file).
- `Install/MegaMesh.sp`: hills and sea around the city, scale ×100, middle (0,0,0), and two 2048² pictures of the whole city (colour and light of the distant ground), uv = xz * 9.3005954e-5 + 0.5.
- `common/shadows.lua`: 20 × 20 fields over the city (`lightOffsetsTable`). Shadows reach the value of the field + 75 m.
- `Media/SfxMisc.fchunk`: shaders and pictures of the effects, and the rings of Shift's overlay with their hole for the card (models and pictures: `engine/src/iris.rs`). `SfxParticles.fchunk`: smoke. `Fonts.fchunk`: Agency FB.

## Another city next to the original

A hint by FenderBender from Discord "driver-chat" (2026-12-26). Confirmed in `Media/ScriptsLuaScripts.fchunk` (`configuration/configs.lua`, `configselector.lua`): the start configuration names its files:
`City` (`Install\san_francisco.dngc`), `CityAIData` (`Media\san_franciscoAI.fchunk`, 4.4 MB, road data for AI), `CityLockingPackage` (`Install\citylocking.sp`), `SpooledVehicles` (`Install\dngvehicles.sp`), `SkyPackage`, `Challenges` and others.
There is also an entry "City Art Dev" with a separate city, AI and locks; those files are not in the released game.
Guess, not checked in the game: a new `configEntry` is enough to make the game load its own city without replacing the original. For the engine, `san_franciscoAI.fchunk` is where the roads for traffic are.

## Newer findings by others

**All that others wrote is kept whole and searched with our own names** since 2026-12-28: `code/others.py`, and `find` and `show` of `gamecode.py` (`code.md`). It holds the documents, sources and Lua mods that the user collected and the forum of drivermadness.net; the downloads themselves are gone. Nothing from them was ever run.

From xob0t/driversf-forza (MIT; our copy in `lib/` is from 6 December, the database has the one from the end of December: `python code/others.py read driversf-forza pdl.md`). Counts were made on the files of all 150 cars, addresses are of `Driver.exe` 1.04. What we read in the program too says so.
- **Collision shapes of cars** (`pdl.md`): 0x60 bytes each: matrix 4x4, +0x40 size, +0x44 shape (0 box, 1 cylinder along y, 2 ball, 3 polyhedron), +0x45 material (9 car, 10 tyre, 22 rough: ramps), +0x46 bits, +0x50 half sizes. Bits: 1 switched off, 2 does not touch the world (low ramps), 4 wall of a trailer to drive into, 8 guard against driving under. The first shape of a set is only its frame. A tyre meets the road with its cylinder.
- **Hinges, springs and weight of parts** (`damage.md`): read in the program too, `WORLD.md`, "Damage".
- **Parts that move by themselves** (`panel-playback.md`, `upvh.md`): 13 cars. Kind 1 is a wing, up above 27 m/s and down below 24.3; 0 the wing as a brake, above 0.1 of the pedal; 3 the throttle above 0.5; 2 the ramp of truck 289; 4 turning lights. Keys: place and turn with their time, straight lines between them, 1/120 s a step.
- **Marked places on a car** (`marker-roles.md`): 10 driver, 11 passenger, 57 and 58 rear seats, 47 steering wheel, 63 and 64 windscreen and rear window, 65-68 side windows (where glass bursts), 77 exhaust, 81 engine (sound, fire), 45 and 46 tow hitch, 85 light trails. 69-76 and 92 are read by nothing.
- **Table of vehicles** (SSIC/NONR/`VSCT`, `vsct.md`): 28 bytes: number, kind (0 and 1 cars, 2 heavy, 5 tractor units, 6 trailers, 7 ramp truck, 12 tow truck), driver's pose (0 low, 1 upright, 3 truck, 4 very low), name, how he shifts (lever, paddles, column), automatic or not, class.
- **Lamps of a siren** (records of lamps in a car, `cars.rs`; colours and flashing from 0x8E6F00, read 2026-12-29): kinds 0x09, 0x0D, 0x0E, 0x0F. Colour at +0x2E: 0 blue (0, 75, 200), 6 red, 8 white, 9 xenon; in ours since 2026-12-29 (until then the right half was red and the left one blue on every car). How it flashes at +0x2C: a round of so many seconds in so many slots, a bit for each slot in which it is lit: 0 and 1: always lit | 6 and 7: 2 s, 10, 0x1 and 0x20 | 8 and 9: 1 s, 6 and 6, 0x1 and 0x8 | 0xA and 0xB: 0.5 s, 4, 0x1 and 0x4 | 0xC and 0xD: 2 s, 20, 0x1 and 0x400 | 0xE and 0xF: 2 s, 20, 0x5 and 0x1400 | 0x10 and 0x11: 2 s, 20, 0x115 and 0x45400. The clock of a lamp starts at 0 when it is switched on (0x8E64F0); it gets brighter and darker by 24 a second (6 to 0xB) or 120 (0xC to 0x11), and shines with 10 (0xF3FB68). The table in the memory of the running game is the same (measured 2026-12-29). Which numbers which car has is in its file. Ours still flashes in two halves 3.2 times a second, a guess.
- **Animations of the driver** (`rhd-animations.md`): graphs DriverSport, DriverSaloon, DriverTruck, DriverSport_t in `character_global.fchunk`: steering hand over hand, reversing, being hit from each side. The place of the skeletons and their bones is there too.
- **Order of drawing** (`lights-re.md`, 7): solid things first (their alpha holds the depth), then glass without alpha, then smoke in a picture of a quarter of the size, which fades over the last 0.25 m before a surface.
- **Shadows of the sun** (`vehicle-model.md`): the distance is split 0.25 logarithmic and 0.75 even; only faces turned away from the sun are drawn into them. Cars are never hidden by each other, only by the edge of the picture.
- **Broken glass** (`vehicle-model.md`): about 21 stiff pieces a windscreen; cracks are thin fins that stand 3-5 mm out of the glass.
- **Curves of Wwise** (`engine-sound.md`): the 10 shapes between two points (0 to 9) with their formulas.
- **Colour filters** (`paint-re.md`): `media/SfxMisc.fchunk` holds 64 of them, 16x16x16; the one of ClearDay is the DDS at 4 343 664.
- `handling.md`: the missing parts of the physics are already in `engine`; its last chapters name the numbers of the visible wheels (p585-p595), hanging mirrors (p571-p582) and cameras. A correction: engine torque (p512) works in all cars, not in 23; the parameter only says which way the shaft turns.
- `traffic.md` and `game/traffic_ai.py`: which cars drive on which road (`san_franciscoAI.fchunk`, section AIEX). They do not describe the course of the roads.
- Forks by Somemustangidunno: `driversf-forza-custom` (MIT) has `research/panel-state.md` (a part of the car: touched from 0.19 damage, hangs from 0.50, falls off from 0.54-0.80; one measurement by its author). `driversf-felony-scanner` (MIT) plays police radio; its recordings are from NFS, do not use them.

## Sounds (2026-12-27)

Confirmed on files, unless marked. The layout of the banks is from driversf-forza (MIT), its parser of Wwise banks is in our git history before `c05edf3`; notes in `../rebase/lib/driversf-forza/research/engine-sound.md`. Names are hashed with FNV-1 of the small letters.
- **Cars:** `Install/dngvehicles.sp`, NONR/VSRT: `VSVH` (table of events), `SBAK` (Wwise bank, version 48), `GRBK` (grains of 19 cars: 4-bit differences, the first sample is given, each grain is two turns of the shaft; the low half of the last number is its rpm; read from `Driver.exe`, 0x546B20 and 0x546C70: every sample is multiplied by 8 / 32768).
- **Shared by all cars:** SSIC/NONR/VSRT, bank `8ecb2282`; `VSCH` has its events: rolling, skidding (start, stop), two empty, knock, wind (start, stop).
- **`media/WWiseDefault.pck`** (AKPK): header, languages, list of banks, list of streams; an entry is 24 bytes: number, alignment, size, 0, block, language. Banks: `HUD` (menu, ambience), `Collision`, `Pedestrian`, `Music_01` to `Music_08`, and one with the buses and what every parameter is at the start.
- **Hits:** `media/WWiseCollisions.fchunk`: CPAR (two masks of materials, event, least and largest push, 1 = scraping), SFAD (mask of surfaces, switch for the tyres). Roads are 1 and 5, grass 4 and 7, gravel 2 and 3.
- **Parameters** (read from `Driver.exe`): 0x8B2370 (engine speed, slip), 0x552920 (load), 0x553AF0 (tyres), 0x54FD50 (knocks), 0x48E930 (which hit).
- **Kinds of samples:** 2 = IMA in blocks of 36 bytes, 0xFFFE = plain, 0xFFFF = Vorbis without headers. Its 598 codebooks lie in `Driver.exe`, table of pointers at 0xFE35F8 (version 1.04).
- **Song of the main menu** (confirmed): bank `Bootup` in `WWiseDefault.pck`, events `Mus_FrontEnd_Play` and `Mus_FrontEnd_Stop`; the state `FrontEnd_State` chooses `MainMenu_Light` (stream 285233557, 3:05) or `MainMenu_Dark` (stream 688383439, 6:08), both Vorbis in stereo. `Driver.exe` 0x544830: Light while the progress in the story is below 2, then Dark.
- **Music:** events `Play_Music_Light_00`-`39` and `Play_Music_Dark_00`-`39` (0x542590), 76 exist. Each stream has a mark (chunk LIST, labl) "Mus_artist_title".

## Roads for traffic (2026-12-27)

`media/san_franciscoAI.fchunk`, AIRT/NONR/AIEX: from +0x50 a list of pairs (count, offset); below, the place in that list. Read from `Driver.exe` (0x906DC0-0x907490, 0x910AE0), confirmed on the file: curves end where the next one begins (median 0.1 mm), all lanes for cars lie on asphalt.
- **0x50 roads**, 0x34 bytes: length, +4 and +8 first connection at each end (u16; +4: roads that go on, list 0xC0; +8: roads behind a crossing, list 0xC8), +0x18 first segment, +0x1C name (in 0x178), +0x1E and +0x20 how many connections, +0x26 how many segments, +0x2A flags (bit 1 missing: a tunnel, a guess).
- **Connection**: u16, the low 15 bits are the road, the highest bit says which end of it (0 beginning).
- **0x58 segments**, 0x50 bytes: +0x34 set of lanes, +0x38 first curve, +0x3A first point, +0x3C first distance (u16), +0x40 how many curves.
- **0x60 curves**: three vectors; place = point + s*a + s²*b + s³*c, s in metres. **0x68** points, **0x70** distances.
- **0x108 sets of lanes** (first, count), **0x110 lanes**, 16 bytes: left and right edge in metres to the right of the middle line, +8 kind: 1 cars along the road, 2 against it, 3 people, 0 the rest.
- Which cars drive where: `../rebase/lib/driversf-forza/research/traffic.md`.
**Which cars on which road** (AIEX, pairs from the same list; read from `Driver.exe` 0x916510 and 0x77DA40, confirmed on the file, 2026-12-28): 0x118 sets, 0x120 their lists of models; 0x88 edges of lanes, 0x24 each (u16 +4 road, +0x12 group); 0xE8 groups, 12 each (u16 +8 first record); 0x128 records, 0x14 each (byte +0xD + set = range); 0x158 ranges {start, count, total}; 0x160 pairs {model, weight}. Free driving is the set whose list equals the 14 models (21).

**Outline of the roads** (AIEX, read from `Driver.exe` 0x916C30, 0x91F6D0, 0x91F770 and confirmed on the file, 2026-12-30; ours: `Outline` in `roads.rs`): +0x20 least corner (-4900, -5250), +0x30 greatest (3500, 4900), +0x40 list of cells (offset, size), +0x48 24 and +0x49 29 cells of 350 m, 417 of 696 filled. A cell: +0x20 corners, 16 bytes (x, z and the normal there); +0x24 roads, 0x20 bytes (+0 middle and radius, +0x10 edges, +0x14 numbers of related roads, u16, +0x1A its number, 0x8000 | n for a crossing, +0x1C how many edges, +0x1D how many related); +0x29 how many roads. An edge, 8 bytes: flags (0x18: between two roads, passed over), corner a, corner b. The way in is (dz, -dx).
**Pavements** (AIEX, read from 0x56DCA0 and 0x56E1A0, compared piece by piece at five places, 2026-12-30): 0xA8 pavements (1758, 0x1C bytes): +0 edge in cm, signed, above 0 to the LEFT of the middle line, +4 road, +6 and +8 further edges in list 0x78, +0x0C and +0x0E further links in list 0xB0, +0x10[2] and +0x14[2] links at both ends. 0xB8 (2652, 4 bytes): a pavement and the one it goes on into (0x8000: its far end). A road has at +0x1A its first pavement, at +0x27 how many.

**How a lane leads on** (AIEX; found by Astra, checked by us on the file, in the code and in the running game, 2026-12-28): a road has at +0x0C and +0x0E its first edge for each direction (0 along, 1 against) and at +0x22 and +0x23 how many; so each of the 8014 edges belongs to one road and one direction. An edge has either one direct link (+0x10 & 0x7F = 1; 4199) or one way over a crossing (+0x11 = 1; 3815). **0x90 direct links**, 4 bytes, first at +0x0C of the edge: low 15 bits the next edge, highest bit its direction. **0x98 ways over crossings**, 24 bytes, first at +0x0E: +0x14 the edge it comes from, +0x16 the one it goes to. The file has the two directions in byte +0x13 (bit 0: comes from direction 0, bit 1: goes to direction 1); the game moves these bits to the word +0x0E when it loads the file and writes a number of its own to +0x10, so the bytes +0x0E to +0x13 differ in memory. The engine does not use these links yet.

**How fast people drive** (AIEX, read from `Driver.exe` 0x90D9C0, confirmed on the file and against the set in the running game, 2026-12-28): 0x80 is a list of bytes, m/s, 59 for each stretch, one for every set of traffic; an edge of a lane (0x88) has the first of its 59 at +0x14 (u32), the set adds its own number (byte +24 of its record in 0x118). Free driving: 6 to 26 m/s, mostly 15.

## Particles (2026-12-28)

`media/SfxParticles.fchunk`: an effect is a row of records {u32 key, u32 size, value} without padding, beginning with the name (key 0xD1A0464F, 0x15 bytes). 108 keys have the makers' names (`code/effects.py`): the key gives a place in memory (0x529840), the functions of `particleSystem` for Lua give the name of the same place. Values in fours are four keys in time. `textureUID` finds the picture in the same file. Confirmed: all 299 effects are read to their end, and the exhaust drawn from them looks like the game's (`compare/`, the same place).
**Materials of collisions**: `Driver.exe` 0xE37550, 32 bytes each: bounce, friction, hold; for two things that touch they are multiplied. 9 car, 22 the deck of the ramp truck.

### Voices, horns, parts of the city (2026-12-28)

Confirmed on the files and in the program, unless it says guess.

- **Bank `Pedestrian`** (4158179814): 59 recordings in three lists: event 0x71B0FD98 all of them, 0x738809FB 41 of men, 0x8E98046A 18 of women. In the record of a person (`PDMD`, 72 bytes) +0x40 is his event: 44 men, 29 women. At most 3 are heard at once, the nearest ones.
- **`VSVH`, more fields:** +0x44 the air of a car that is passed (never for the player's own), +0x54 horn, +0x5C its end, +0x58 horn for two more reasons, +0x7C its own wind if it has one.
- **The shared bank** of `SSIC` holds 36 recordings that nothing in it uses: the banks of the cars play them (horns, pops), 3873 times in all.
- **Four classes of cars** (parameter 0xBF71C30C): 0 the player's, with everything; 1 the nearest others, up to six: engine, exhaust and the air of passing; 2 cars that a script names, with everything; 3 silent.
- **Two parameters for every sound at a place:** 0xD4E9EA67 how fast it moves against the ears, 0 to 75 m/s; 0xC0DFB1CD the same along the line between them, divided by 330, below 0 when it comes closer.
- **`Install/WWiseAmbient.sp`:** 13 pieces `AMBR` / `NONR` / `SBAK`, a bank each (`Amb_Region_001` and so on); seven of them are the same.
- **`AMBV`** in `san_francisco.dngc` (GEGR / NONR): 128 records of 32 bytes: x, z of one corner and of the other, +0x10 event that starts, +0x14 that stops, +0x18 number, +0x1A rank, +0x1C hash of the name. The highest rank counts; event 0: not used. After +0x1000 lies a second list of rectangles, for the reverb (guess).

## People (2026-12-27)

`Install/character_global.fchunk`, PCKG with MDXN and NONR, confirmed on the file.
- **PDMD**: 73 descriptions of 72 bytes from +0x50: name, +24 shape, +32 skeleton, +40 thing in the hand, +48 palette, +56 row of the palette (times 2048).
- **MODL**: as in cars; level of detail 4 has about 1900 triangles. Points of 20 bytes in half precision: place and u, normal and v, two bones and their shares.
- **Colours**: the picture has 16 people in 4 x 4 fields; its alpha, divided by 16, says which of the 16 colours of the row goes over it.
- **UPCB**: skeletons. `skel_if` and `skel_im` have 16 bones of 0x70 bytes: name, +0x24 parent, +0x30 turn, +0x40 place, then the same the other way round.
- **AGRA**: animations, the next chapter.
- **People of the story** (Tanner, Jones, Jericho) hang on `skel_gm`, 60 bones with fingers and face. Tanner's shape is not in this file: it is the first `CHAR` piece of `Install/Challenges.sp` (MDXN: one picture 1024 x 512, points of 24 bytes with four bones and four shares; NONR/MODL: the number of the shape at +0x50, the same as at +24 of `DriTanner` in PDMD). Confirmed on the files.
- **How the game lights them** (pixel shaders in the same file at 0x1700C, with a map of bumps, and 0x35A18, without; read 2026-12-28): sun on the surface, ambient light between two colours by direction, and a highlight = (reflected light · view) to the power `g_hSpecularPower` of the material × the alpha of the picture. The mod Skin And Cloth Fix only squares that highlight, because on the PC skin and clothes shine too much. Our engine has one made-up highlight for everybody (`BARE` in `carmodel.rs`).
- **Hinges of doors** (confirmed on the files of 6 cars and in our picture, 2026-12-29): panels of UPVH with the roles 31 (left door), 32 (right), 54 and 55 (rear left and right) have a hinge, point and axis, as bonnets have, but the limit 0: the game never opens them. The DeLorean's axis lies along the car, so its doors go up. The rear doors of car 271 have none.
- **Where people sit in a car**: UPVH records of type 3 (markers), role 10 the driver, 11 the passenger, 47 the hub of the steering wheel. Read from 15 cars.

## Animations (2026-12-28)

`Install/character_global.fchunk`, PCKG/NONR/AGRA, 3.5 MB. Read from `Driver.exe` (addresses in `code/names.txt`, "animation") and confirmed on the file: 550 clips are found, their sizes agree to the byte, none lies over another, together 95 % of the block. Reader: `engine/src/moves.rs`.
- **State**: begins with four distances from itself to clips (0: none), its name is at +0x40, the first clip mostly right behind. 435 states point at 426 clips; the other 124 clips hang on something not read yet.
- **Clip**: +0x24 length [s], +0x28 and +0x2C fading in and out, +0x34 size in bytes, +0x38 how it fades (bits), +0x3A number of tracks, +0x3E how many words of 8 bytes come before the tracks, +0x40 one bit for each track, tracks from +0x50.
- **Track**, one for each bone in the order of the skeleton, and mostly one more: the way of the whole figure over the ground. u16 number of turns, u16 number of places, u16 1 = not packed, 16 bytes a key (read in the program only: no clip of this file has it), then from +8 distances from the track: times of places, turns, times of turns, places. The whole: 24 bytes, turns, places, times, each rounded up to 4.
- **Time**: one byte, 1/30 s, begins again after 255. **Place**: three i16 / 4096, metres, seen from the bone above. **Turn**: three i16 with 15 bits each and one low bit: the bits of the first two say which of x, y, z, w is left out, the third its sign; it counts 16383, then the whole is made one long.
- **Which skeleton** (by the length of the bones): 171 clips skel_im, 148 skel_if, 73 skel_gm, 55 skel_gf, 83 the arms in the cockpit (skel_ica), 16 birds with 60 tracks, 4 others.
- **Graphs**: PedsMale, PedsFemale (walks, sprint, eight ways to jump aside, turning round, stopping, frights at a horn), PedestrianChaos, DriverSport, DriverSaloon, DriverTruck, DriverSport_t (steering, hand over hand, reversing, blows from four sides), the passengers of the same cars, birds (sitting, flying, gliding, landing), OutdoorTest.
- **Graph** (Claude 2026-12-29; read in 0x8610F0, 0x860790, 0x85EDE0, 0x85F620 and confirmed on the graph `Perched`), offsets from its name: +0x24 how many states, +0x28 links, +0x2C events, +0x30 values that steer it, +0x3C the skeleton (the word at +0x28 of it: two graphs are called Flying), then where the states (+0x40, always 0x80), links (+0x44), events (+0x48) and values (+0x4C) begin.
  - State: +0x60 bits (2: it begins here), +0x64 its number, +0x68 how many links lead out, +0x70 how far to the next state, from +0x80 on the numbers of its links. Its clip turns round and round when bit 2 of +0x38 is set.
  - Link and event, 0x40 bytes: +0 the condition (0: the part of the clip that is over lies between +8 and +12; 1: the event with the sum at +8 has come), +0x20 the odds, +0x28 the state it leads to, +0x30 seconds of going over, -1: those of the clip (+0x28). Events are asked first, and not when they lead to the state that is on. With several open links the odds are shares.
  - An event is the sum of the bytes of its name in four places (0xBC9340), such as `TRIGGER_TAKEOFF` = EB2C1E3E.
  - The game takes a step 20 times a second (0x573C00). The figure goes on by the way of the whole clip divided evenly by its length (0x860080, 0x573C40), only of the state that is on.
  - States that mix several clips and the values that steer them (the graphs of the people) are not read by our program.
- **In the running game**: 0x8609C0 works out a pose and leaves it for the arms in the cockpit at 0x1214400, 64 times turn and place. So a pose can be copied from there too and laid beside ours. Not tried.

**Every picture of the game** (confirmed on the files, 2027-01-01): `python rebase/ui/textures.py` lists 2831 DDS pictures of 31 files (3301 with copies) with place, UID, size and format in `rebase/ui/out/textures/list.csv`; with `--sheets` it also draws them on sheets, 200 on each. In all packs `DDS ` follows 16 bytes after the UID in a `TEXC` (`UIDC`, `DXTC`). 2720 UIDs: the 11 pictures in `Locale/*/billboards.sp` share one, the game puts one of them in the place of another (`BillboardManager.LoadNarrativeBillboard`).

## Interface: `media/GUI_*.fchunk` (2026-12-28)

Everything on the screen is made with "Menus Master": pages of objects and scenes that move them. The layout was described by the makers of MenusMaster (no licence: facts only, no code), then confirmed on the files with our own reader: `ui/check.py` goes through 311 pages, 24 834 objects, 3608 scenes and 62 004 tracks without a mistake. `GUI_SplitScreen` has another version (171): its texts end 8 bytes earlier, all that is read lies in the same places.

- **Packages:** `SinglePlayer` (block `Master`, page `Master`: all instruments, 2149 objects, 481 scenes; block `Pause`), `FrontEnd` (`Main`), `Permanent` (messages, loading), `FilmDirector`, `Online`. Beside the blocks: pictures (`TEXC`, DXT1, DXT5 and a few not compressed), flat meshes (`MODL`, `SBBH`, `VXCK`, `IXCK`). Fonts: `Fonts.fchunk`; a font is found by the CRC-32 of its name that begins with 0. The font Agency also holds coloured pictures (seen on 2026-12-28): 0x250-0x25F buttons of an Xbox pad (X, Y, B, A, LB, RB, LT, RT, Start, Back, sticks L and R, cross, cross up, cross down, L up), 0x260 L down, 0x28E and 0x28F cross left and right, 0x2B0-0x2D2 more (sticks to the sides, a heart, a clock, a lock, a garage, WP, a mouse). Texts `ID:n`: `Locale/<language>/global.fchunk`.
- **Block `SDF4`:** version 173, size at 16, body from 20. Pointers count from the body. Behind the body: +4 how many pointers, +8 records with a class, +12 classes; from +20 the places of the pointers, the places of the records (each holds the number of its class), names of 64 characters, the place of the menu. Menu: +0x1b0 pages, +0x1b4 their list.
- **Page:** +0 name, +0x40 the page behind it, +0x48 the one before it, +0xac the order of drawing (the group "D"), +0xc4 scenes.
- **Object:** +4 name, +0x10 page, +0x3c parent, +0x40 what it takes from the parent (1 x, 2 y, 0x40 turn, 0x100 and 0x200 scale), +0x54 colour, +0x58 how it is mixed (0 as it is, 1 added, 2 taken away, 3 multiplied, 4 middle, 5 instead), +0x6c 0: light is added, 2: ordinary, +0x7c place, +0x80 anchor, +0x94 scale, +0x98 turn, +0xb0 size in parts of the screen, +0xbc what it shows. Places are parts of the screen, sizes are pixels at 1280x720.
  A point is **first scaled, then turned** (the slanted ends of the bars show it; the other way round they are upright).
- **Masks:** a zone with mode 3-10 writes mask 0-7 with its pictures; an object with that bit in +0x23 is seen only there. So a bar is a mesh pushed under a mask.
- **Scene:** +0x4c and +0x50 first and last frame, +0x40 its objects, each with tracks. **60 frames a second** (written at the start of every scene). A track: +12 what it moves (`CHANNELS` in `ui/scenes.py`), a fixed value or keys: frame, value, shape (tension, Hermite, straight, step, Bezier: as in LightWave) and four numbers.
- **What the game does with them:** starts scenes, gives texts to objects, and sets a scene to a frame: `car_damage_bar` 0-100, `sp_resourcebar_animation` 0-160 (the longest of four bars). When which scene starts is **a guess** made after the names and the user's pictures.

## Cutscenes: `Install/cutscenes.sp` (2026-12-29)

Read in the program (0x81E730, 0x81ED10) and confirmed: our reader (`engine/src/cutscene.rs`) goes through all 88 scenes to their last byte. 88 pieces `CUTR` and one `SSIC`; in each a `CTSN`. The number of a scene is its place in the file; the names stand in the script `enginecutscenedirectory.lua`. `media/CutScenesPreloaded.bin` holds four tests of the makers (a number, then where each begins) in another layout, not read.

- **CTSN:** "CTSN", number, length in seconds (f32), how many tracks; from 0x10 the tracks; then the size and a block of texts (moods, effects); then what is embedded, mostly animations of people: name, size, data from the next 32 bytes on.
- **Track:** kind, its number, how many properties and these; then for each channel of the kind how many keys, and the keys: second (f32), way to the next key, 1 to 12 numbers.
- **Kinds** (the switch at 0x81E7B0, tables from 0xE31078 on): 0 camera, 1 which camera is on, 2 trigger, 3 corona, 4 mood, 5 film (Bink), 6 time, 7 attachment, 8 block for traffic, 9 world, 10 car, 11 models to load, 12 person in a car, 13 person to load, 14 people of the street, 15 person, 16 prop, 17 particles, 18 sound, 19 effect.
- **Way to the next key** (0x822990, 0x8229D0): 0 stays, 1 and 3 to 5 straight, 2 and 6 to 8 a curve of the third degree through four keys (0x8230D0; turns: SQUAD, 0x821400); 3 and 6 begin gently (t cubed), 4 and 7 end gently, 5 and 8 both.
- **Turns** are three angles in radians: nose down, heading, lean (0x822BD0). Between keys they go the short way.
- **Camera:** place, turn, angle of view across (radians, at 16:9), which track it looks at and a point beside it (0x828DF0), shaking in three waves with a share for each axis (0x828A80, 0x828620, 0x8287B0). Its properties say on which car it hangs, and whether only with its place (0x821F30). 605 of 610 changes are plain cuts.
- **Car:** there or not, place (**the road under the car**, not the middle of the body: measured), turn, pedals, steering (right is above 0), gear (0 none), engine speed and load, handbrake (first number of `SWITCH`: read as such, not confirmed), lamps (5: siren, 1 on; on the patrol cars), and blows, dents and dirt that we do not use yet. Properties: number of the car, paint and body from 1, driver, three passengers, is it the player's.
- **How the game leads a car** (channel 3; read in the program 2026-12-29): 0 exactly along the track: at each step it gets the speed that brings it to its place 1/120 s later, up to 99 m/s and 9.9 rad/s, and the pedals of the scene (0x82F590). 1 and 2: up to 32 places of the track, 1/64 s apart, go to the car (0x82EEA0); they drive behind them with full physics, all cars of a scene (0x8E1F40, below). 3: only pedals, steering and physics (0x830670). Of 770 cars 330 know only mode 0, 213 only 1 or 2, the rest change.
- **The driver behind points** (read 2026-12-29, ours is `engine/src/follow.rs`; confirmed by scenes 60, 65, 66). Once a beat (0.04 s) it looks 0.2 s ahead: speed = that of the way there + (gap + speed difference / 8) / 0.5 s; direction = from its front axle to a point 3 m before the front axle of the car on the way (0x8E1F40). Then 0x447310 chooses one of eleven cases by how far the tyres are bent: straight on, grip, countersteer, handbrake, full gas in a slide and so on. Below 10 m/s and nearer than 2 m the wheels turn at a given speed, without pedals (byte +0x16 of the controls, 0x8BC6E0, 0x8BEE70). The wheel turns as told, at most 4 rad/s, without the help for players (byte +0x15, 0x8AF860).
  - Mode 1 also pushes the car a little at every step: place, speed, turning (0x8DFFE0), once it has been within 0.5 m, 15 degrees and 7 m/s of the way. Mode 2 never does. 0x8E19D0 does not run in cutscenes, its flag is not set.
  - **Property 13, the speed when the car appears** (0x82FF20): times the speed between the next two keys of its place; when the place jumps there (both keys at one time) it is the speed itself in m/s (10, 20, 23 and 30 occur). The gear is the one that pulls best. Property 12: the car points where the way goes, not as the key says.
- **What a camera hangs on or looks at** may also be another camera or a person: its own place counts (measured, scenes 70, 71, 65).
- **People** (read by GPT 2026-12-29 in the program, sizes and references checked on all 88 scenes):
  - Kind 15, person: 0 there or not, 1 animation, 2 place, 3 turn, 4 which figure (a text), 5 to 7 switches of unknown effect (0x829460). 136 tracks, birds among them. The place is confirmed by a camera of scene 65 that looks at one.
  - Kind 12, person in a car: its two properties are the car's track and the seat; channel 0 is the animation (0x82B2D0). Kind 13 loads a person, 14 sets the people of the street (0x82C240).
  - An animation's key: when the first number is -1, the second is the byte in the block of texts where its name begins; the clip is the embedded piece of that name (0x821EA0, 0x821BF0). 374 of 382 keys find theirs; the eight others (scenes 3 and 31, `ch7_crash2_02`) name clips that are not in the file.
  - Embedded pieces: after the texts a name that ends with 0, the size, then the data from the next 32 bytes on. 236 clips; at +16 the clip of AGRA begins, all sizes agree to the byte. 61 tracks (213 clips), 60 (6) or 17 (17), the last one for the motion of the root.
  - Figures (GPT 2026-12-29, checked on all 88 scenes): the text of channel 4 is looked up among 347 names (0xF311A0); its record (0xF31720, 16 bytes) begins with the number of the shape, which stands at `MODL` + 0x50 + 0x60 * j. All 41 names used are found: 22 in `Challenges.sp` (the people of the story), 19 in `character_global.fchunk` (17 of the street, two ravens). Records are filled by 0xDA86E0.
  - Skeletons, in `character_global.fchunk`: `skel_gm` (18 figures) and `skel_gf` (4) with 60 bones, `skel_im` (11) and `skel_if` (6) with 16, `ravenh_skeleton` with 59. The order of bones differs between them. By the lengths of bones 205 of 213 clips fit gm and 8 gf; in 132 of them one bone does not fit, not known which.
  - The last track of a clip, the motion of the root, is empty in all clips of people: they stand where channels 2 and 3 say. In those of the birds it is a constant shift.
  - **Who sits in a car** (2026-12-29, checked on all 88 scenes: 698 places): properties 4 to 7 of a car's track are the driver, the one beside him and the two behind: -1 nobody, otherwise a row of `PDMD` counted from 73 (0 Tanner, 1 Jones, 41 Leila). Their places are the markers 10, 11, 57 and 58 of the car (group 3), 47 is the hub of the steering wheel. The middle of the first bone is a shift from that place (0x567E60, 0x560580; GPT and Claude found it apart from each other). The turn of the marker is left out in ours.
  - **`PDMD`** in `character_global.fchunk`: rows of 72 bytes: name, +24 number of the shape, +32 of the skeleton. The street's figures are called otherwise in a scene: f1 = row 0 to f7, m1 = 7 to m8 = 14, f8 = 36, f9 = 38, `convict_02` = 41, `FWt2069` = 186, `FWt2070` = 187, `spook1` = 189, `spook2` = 190; `_Clone` and what follows is cut off.
  - The third number of a key of kind 12 is how many seconds one clip goes over into the next. After its end a clip goes over to the ordinary sitting within 0.2 s (0x567DE0), on foot at once (0x57F2D0).
  - Kind 15: channel 5 is seen or not (scene 79 has persons twice, one after the other), channel 7 a shadow under the feet and no foot planting (0x829460; GPT). An animation key whose first number is not -1 is an event for the game's own graph, a number in the list of names at 0xF31080 (2 `TRIGGER_IDLE`, 50 `TRIGGER_SPRINT`, 67 `TRIGGER_TAKEOFF`; only these three are used).
  - **Place and turn of a person count only at the moment he appears** (0x8295DC); from then on only the animation moves him.
  - **Ravens** (Claude 2026-12-29): 50 tracks in 12 scenes, all `RavenHigh_Perched`: shape 0012518C56B0A626 (level 4: 5358 corners), `ravenh_skeleton`, graph `Perched` (record 195, 0xDA86E0). Nine times a clip of the scene lets one land. `TRIGGER_IDLE` stands in no link of that graph and does nothing.
  - Which graph people without a clip are in: the street `PedsMale`, `PedsFemale`, `convict_02` `PedestrianChaos`, those of the story `Vehicle Default`, which is not in `character_global.fchunk`; how those stand then is not known.
- **Films, sounds, moods, effects, props** (GPT 2026-12-29 in the program, partly after xob0t's notes; the counts run again by Claude on all 88 scenes, 0x82A430 and 0x827960 read again; nothing measured in the running game):
  - Kind 5, film (0x82A430, 46 scenes, one track each, no properties): channel 0 the file, a text of the scene, below `common/fmv`; 1 on or off; 2 where on the screen, four parts of one: the whole screen, but 0.25 in scene 4 and 0.2 in scene 5; 3 marks for keeping time; 4 priority; 5 catching up. The film has a clock of its own that is brought back to that of the scene. It begins when channel 1 goes to 1. Its end is not the end of the scene: `ch1_sm1_01` lasts 15.6 s, its track is on for 57.5; scenes 19, 21, 37 and 76 have films 0.6 to 1.8 s too short. At its end the game closes the film and gives up its pictures (0x84FE50, 0x84F570, 0x84F320), so the city is probably seen again: a guess, not measured.
  - 33 of the 48 films have an alpha channel (yuva420p, 1280x720), 15 have none: `ch0_coma`, `ch2_coma`, `ch4_coma`, `ch1_sm1_01`, `ch9_finale_01`, `mis_ch7_dejavu_01`, `Recap1` to `7`, `evidence_intro_splash`, `menus_bg`; no scene names the last two. The colours are multiplied by alpha already (measured by Claude 2026-12-29 on `cuv_area01` to `03` and `ch6_sm6_02`: where alpha is partial, the light never exceeds it and white equals it).
  - Sound in the films: most have nine tracks, numbers 0, 1, 3 to 9 (1 and 4 stereo). The game plays two (0x8501B0): number 1 at 0.708 and one it chooses at 0.891, 1 the music and noises, the other the voices. Which one stands in the game's own `gameconfig.txt`: `VIDEOVOCALID=ENG:0, FRE:5, ITA:6, GER:7, SPA:8`; a language that is not there, such as Polish, gets that of `DEFAULTAUDIO`, English (0x84F2E0, 0x867C60; Claude, 2026-12-29). Track 3 is silent, 4 another stereo mix, 9 further voices of nobody in that list.
  - Which film when (scene, file, seconds of the scene, in brackets how long the film is): 0 `ch0_ambulance_01` 0.000-64.500 (64.231); 1 `ch0_coma` 4.269-23.568 (19.186); 2 `ch0_crash1_01` 0.000-22.850 (22.990); 3 `ch0_Crash1_02` 0.000-81.599 (81.748); 4 `ch0_gp_billboard_do_it_tanner` 0.000-38.973 (40.073); 5 `ch0_gp_billboard_locked` 0.000-20.000 (20.053); 8 `ch0_introduction_01` 0.000-171.000 (172.406); 9 `ch0_introduction_02` 0.000-132.100 (133.166); 10 `ch1_civ` 0.000-67.000 (67.501); 11 `ch1_krugarrest` 0.000-44.900 (45.512); 12 `ch1_sm1_01` 0.000-57.500 (15.616); 13 `ch1_tj1_01` 0.000-68.000 (68.869); 14 `ch1_tj1_02` 0.000-27.075 (27.060); 15 `ch2_civ` 0.000-46.514 (46.546); 16 `ch2_coma` 6.010-23.450 (17.484); 17 `ch3_civ` 0.000-52.000 (52.019); 18 `ch4_civ` 0.000-52.500 (52.552); 19 `ch4_coma` 9.236-32.005 (21.388); 20 `ch4_sm4_01` 0.000-64.900 (65.399); 21 `ch4_tailingkrug` 0.000-36.414 (35.369); 22 `ch5_civ` 0.000-76.500 (76.676); 23 `ch5_sm5_01` 0.000-86.691 (87.053); 24 `ch5_sm5_02` 0.462-67.500 (66.633); 25 `ch6_civ` 0.000-72.500 (72.339); 26 `ch6_sm6_01` 0.000-40.887 (40.907); 27 `ch6_sm6_02` 0.000-26.783 (32.367); 28 `ch7_civ` 0.000-46.750 (47.581); 29 `ch7_crash2_01` 0.000-31.450 (31.465); 30 `ch7_leilaarrest` 0.000-41.100 (41.208); 31 `ch7_sm7_01` 0.000-100.432 (100.534); 32 `ch8_sm8_01` 0.000-136.500 (136.903); 33 `ch9_finale_01` 0.000-78.733 (78.745); 34 `ch9_finale_02` 0.000-51.000 (51.051); 35 `ch9_finale_03` 0.000-200.000 (201.234); 36 `cuv_area01` 0.000-17.000 (29.229); 37 `cuv_area02` 0.000-13.000 (11.211); 38 `cuv_area03` 0.000-12.000 (18.252); 63 `mis_ch2_realpolicework_01` 9.000-15.036 (7.074); 76 `mis_ch7_dejavu_01` 32.053-39.000 (6.340); 81 `Recap1` 0.000-38.500 (38.572); 82 `Recap2` 0.000-44.750 (45.212); 83 `Recap3` 0.000-40.000 (40.474); 84 `Recap4` 0.000-32.599 (33.100); 85 `Recap5` 0.000-33.500 (33.500); 86 `Recap6` 0.000-37.500 (37.704); 87 `Recap7` 0.000-37.000 (39.206).
  - Kind 18, sound (0x827960, one track in every scene): channel 0 the listener, 1 what it listens to, 2 the state of the music (0, 1, 2 become 0, 4, 3), 3 events, 4 commentary (44 texts in 27 scenes, such as `CITYUNLOCK01`). An event is: 0 play and stop at the end of the scene (80 times), 1 stop (never used), 2 play and let it end (78); then the number of the bank and of the event. All 158 are found in `media/WWiseDefault.pck`. They have no place of their own: all are played on one shared source (0x72E0F0). Channel 0 sets where the ears are, channel 2 is not music but how the camera listens (0: from behind, 4: the driver's eye, 3: bumper; 0x5459A0). A call that makes the city quieter was not found there (GPT 2026-12-29, not measured).
  - Kind 4, mood (0x82AE40, 78 tracks in 59 scenes): the property is the name, the channel how strongly it counts, always 0 or 1 at its keys. Several do not add up: each writes its own number into the record of its name (0x49FAA0, one list for each view), and of two with the same name the later one stays; a second without a key writes nothing. When the track ends its record is set to 0 (0x82B040). Different names are laid over each other in the order of the list (0x4A0270): for each of 14 channels the first one takes its weight (times its own factor for that channel, 0x49FF10), the next one its weight of what is left, and so on; so two of one half count 0.5 and 0.25, and nothing is divided by the sum. The moods of places and the user's own stand in the same list (0x6592D0 kind 1, 0x658E50); a scene's is of kind 3 and comes before them, only kind 4 before it (0x4A0400, read again by Claude). At weight 1 it covers those below wholly only in channels whose own factor is 1 (GPT 2026-12-29). Not known: which calls give the ordinary mood of the city.
  - Kind 19, effect (0x82B7E0, 130 in 14 scenes): number of the effect, a size (always 1), the track it hangs on (0 none), place, turn. Each key starts its effect once, by itself; the next key does not end it (0x82B8E0). The number is a key into a list of groups at +0x9FE9C of the particles, a default one when it is missing (0x51F0C0); each member of the group is an effect of its own (0x529370). A group: how many members at 0, from 8 on 16 bytes each, the first two words the effect. The list is `SFXV` in `media/SfxParticles.fchunk` (0x51F620; found by GPT, confirmed on the file by Claude 2026-12-29: 89 groups, how many members at 0, the number at 4, sizes agree to the byte); the effects themselves are `SFXT` there. Of the first two keys of every track only number 2551472150 is missing (scenes 68 and 78). **How long an effect lasts** (GPT's tenth task after xob0t's notes, read again and counted on the file by Claude 2026-12-29): its place may be taken by another one when its count of loops is below 1 and the life left of its emitter is not above -(life of a particle + how much that varies), so the last particles die first (0x522500). In `SFXT` from 8 + the word at 4 on: key, size, data; all 299 end to the byte. Seconds (f32): 0x0A73172B life of a particle (0.04 to 50), 0x7ADABBFE how much it varies, 0xBDAAB647 life of the emitter (0.02 to 10000; mostly 0.1), 0x9D83CB86 the same at its beginning; the vectors 0x8D594B8F, 0x15599B99 and 0xFE23EAB7 how many particles come. The count of loops (0x9D26AD10) stands in none of the 299, so the program's default counts; that 10000 means "for ever" is a guess. That the numbers are seconds is confirmed: the step is 1/120 s and is taken away from them (0xBE1D60). **All fields of an effect** (GPT's eleventh task, 2026-12-29; name of the field = its key, from the program's own table at 0xDEF7B8): the whole list with places, types and ranges lies in `../ReDSF-gpt11/FINDINGS.md`; the main ones: gravity 0x22295116, size 0x38B47E33, drag 0x9A8AD3A3, wind 0x2B952E7C, colour over life 0x5F8B400B with its times 0x4B9E305F, width 0x13B6690B, height 0x64B1599D, turn 0xB3A1B867, picture 0x95563A1D, texture 0x9F43D599, material 0xD40D63C0, speed 0xC9EE6D46, how many at most 0x956BB1FA. How the pictures lie in a texture and how drag counts is not read.
  - Commentary of a scene (channel 4 of kind 18; the same task, the search read again): the text is a name in a list of up to 250 events, compared without regard to capitals (0x731EB0, called through 0x734190). The speech lies in banks `Speech_00000` or `Speech_00` (0x48F310), subtitles are asked for only when the line has a number for them (0x72F250, GPT). The bank is the number at +0x7C (`CMMS`) or +0x190 (`CMFD`) of the piece that holds the event, not made from the number of the line (GPT's eleventh task). A line has up to three versions: byte +0x86 says which, events at +0x60, subtitles at +0x6C (0x731000, read again by Claude). There is no loudness for a single line. A subtitle: groups of 16 bytes a piece, seconds from and to at 0 and 4, the text at 0xC (0x4961A0, GPT). Not found: which bank a name of a scene lies in (nobody has gone through the files for it yet).
  - The city's sound during a scene: the music is paused at its start and goes on at its end (0x825320 calls 0x84E400, 0x825A70 calls 0x84E430). Whether the city gets quieter is still not known; only a measurement can say it.
  - Kind 16, prop (0x82C850, 377 tracks in 46 scenes): property 0 is looked up in two lists of `Driver.exe` (178 keys at 0xF33960, numbers of models at 0xF333D0); 376 are found in `MODL` of `san_francisco.dngc`, only track 38 of scene 80 is not. Channel 0 there or not, 1 breaks it (17 tracks), 2 place, 3 turn, 4 fading (never used). None hangs on anything, 356 never move; the others are single barriers that turn on their place.
    - Properties 1 to 3 are a speed in m/s in the axes of the world, as if something of that speed hit it (0x82CB90); 4 the track it hangs on, 5 only with its place (0x82CBF0, 0x82CC00).
    - Breaking: the thing no longer follows its keys, also when the program refuses to break it (0x82C850). The blow always counts as a light one, because the scene gives no force beside the speed (0x588800, 0x58CFE0). It comes whole again whenever channel 0 puts it there anew. In scenes 3 and 31 one breaks a hair before it appears: one step in the game.
    - A model that is not found leaves the thing out, and it is not asked for again until it is put there anew (0x82C560). Key of track 38 in scene 80: CD2E048D.
    - +0x14A is not about bumping: it says over how many steps the place is blended (0x588860, 0x590380). Not known: whether cars of the scene bump into these things.
  - The 5 camera changes that blend (0x827F60, 0x828150): place and angle of view go over in a straight line, the turn on the shortest way round, all with the same eased part of the time between the two keys of the choice. Both cameras go on moving meanwhile. Each camera shakes by itself before that (0x828A80 is called from 0x828DF0), and the end of a blend is no cut (+0xCC stays 0). Scenes 7, 35 (twice), 69 and 73.
  - `SCREENOFF`, channel 3 of a camera, does not switch the screen off: it moves the picture aside in the lens, and all 765 keys are 0.

## Cards of the cars: `Install/gui.sp` (confirmed, 2026-12-28)

- 921 pictures (`SPOI`: a flat mesh and a `TEXC`, DXT5), then `SSIC`, `NONR`: `UIDL` (how many, then 12 bytes each: CRC-32 of the name that begins with 0, number of the picture), `SPOL` (the numbers in order of their places), `SSLP`.
- 221 of them are cards of cars, 512 x 256: the car on a grey background with the maker's sign, turned the other way than in our pictures. Small signs are 64 x 64.
- Which card belongs to which car: `vehicleStats[id]` in the script `vehiclestats.lua`, `Picture1` (card), `Picture2` and `Picture3` (large and small sign), 146 cars. Without a card: 123, 131, 277, 289, 302.
- **The paint on the card is written nowhere** that we have found: it is only in the picture. `FIRST` in `engine/src/cars.rs` has it as a number of the paint, compared by the colour of the body and by eye; where a car has no paint quite like its card, the nearest one was taken.

## Signs of the map by number: `media/NonCityGadgets.fchunk` (2027-01-01)

Confirmed on the file. After the text "UID Lookup" + 40 bytes: how many (244), 8 bytes, the numbers the scripts use (2 bytes each), then their models (8 bytes each). 300, 301, 302: challenges of speed, chase, stunt; 285, 282, 287: activities; 288: dares; 289, 290: film tokens.
The ground of the map in the pause menu is a second pair of 2048² pictures in `Install/MegaMesh.sp`, 0x2AC6B99EF4491250 (colour) and 0x2AC6B924F2491250 (light); no material names them, confirmed by laying them over the running game's map. The pair of the distant hills beside it is another one. Middle of the map: +x right, +z down, 0.1625 and 0.2756 pixels a metre on a screen 1280 wide (measured).

## Signs of a film token: `media/NonCityGadgets.fchunk` (2026-12-29)

Two flat models with coloured corners: 0x2D48F77060211210 over the street, 0x2D48F8737A211210 on the small map. Attributes: place 0, colour 19, place on the picture 8; the picture is `g_texDiffuseMap` of the material. `map.rs`, `emblems`, paints both when the game starts. Found by naymapl (pull request 4).

## Streets of the minimap: `media/NonCityGadgets.fchunk` (2026-12-28)

Confirmed on the file and in the running game; read by `streets` in `engine/src/map.rs`.

- 29 x 29 cells of 512 m from -7424 on, each a model named "1" to "841": 1 + column + 29 * row, the column counted from x, **the row from (7424 - z)**. The file holds the CRC-32 of the name. Not every cell has one.
- Material `minimaproad.matxml`: 210 meshes, 77 054 triangles. A corner has 20 bytes: place in the world as four floats, colour as four bytes.
- The colour says what it is: white streets, black edges 2 mm lower, grey (106) alleys, brown (171, 127, 79) tracks.
- How the game looks at them: `minimapsupport.lua`; `WORLD.md`, "The map".

## Locked districts: `Install/citylocking.sp` (2027-01-01, confirmed on the file)

49 `CTYE`, one for each lock: 9 of the story, the rest `Online_*`. Reader: `engine/src/locks.rs`.
- `NONR`/`CTYS`: u32 at 8 offset of the points, at 12 of the barriers, u16 at 16 and 18 how many, u32 at 20 the key. Points of the edge 16 bytes (x, 0, z, 1); barriers 48 bytes: middle, direction along the edge, width at +0x20
- Key: the low 16 bits of (c >> 16 ^ c), c the complement of a CRC-32 of the name begun with 0 (0xBA6E10, 0x649DF0)
- `NONR`/`CTYR`: u32 at 4 the offset of a bit for each road, 1: traffic may drive there. The same as the edge for every road that lies wholly inside or outside (0 of about 1,220 differ in Level1 to 4)
- `MDXN`/`DRSP`/`TEXC`/`DXTC`: 512 x 512 picture, 8 bits, white inside, for the maps. It covers 14,848 m around the middle of the city (measured on the outline: within 4 m in 41 of 42 locks). Level4, the whole city, is all white
- Roads open: Level1 354, Level2 594, Level3 796, Level4 1,233

## Water (2026-12-27)

Confirmed on files and in the running game. Material program `water/sea_01`: `g_texDiffuseMap` is one picture of the bottom of the whole bay (uv = world xz * 9.3006e-5 + 0.5), `g_texNormalMap` and `g_texNormalMap2` are two maps of waves (uv = xz * 0.1 and xz * 0.006, direction in the channels G and A) that drift by (-0.02, 0.004) and (-0.0016, 0.0016) a second, `g_texCubeMap` holds the clouds it mirrors.

## Cars of mods: `mods/<name>/cars/<name>.car` (ours, 2026-12-29)

Written by uni-ReDSF, the importer in its own repository; read and checked by `engine/src/carfile.rs`.

Whole numbers are 32 bits, little-endian, unless something else is said. "Text" is its length and UTF-8. Axes: +x left side of the car, +y up, +z front, metres. The outside of a triangle is the side its corners run counter-clockwise on.

| What | How |
|---|---|
| magic | `RDSFCAR2` |
| name, game it comes from | text, text |
| like | number of the car of Driver that gives handling and sound; 0: the nearest one, after `NAME.specs` beside it |
| paints | count; each: colour (3 floats, linear), metal in it (1 byte) |
| wheels | count (always 4); each: hub (3 floats), radius. Left front, right front, left rear, right rear |
| exhausts | count; each: 3 floats |
| shadow | count of floats; nine for a triangle: a simple body that only throws the shadow |
| pictures | count; each: length, a DDS file (DXT1 or DXT5, with all smaller versions) |
| surfaces | count (at most 64); each: name (text), kind (1 byte), inside (1 byte), picture (number, 0xFFFFFFFF: none), colour (3 floats), highlight, its power, reflection, reflection seen from the front |
| parts | count; each: surface, wheel (1 byte, 255: the body), points, triangles |
| point | place (3 floats), direction (3 x 16 bits, 32767 is 1), uv (2 floats), light (1 byte, 0: a dark corner), lamp (1 byte) |
| triangles | count of corners, then the numbers of the points |

- **Kinds:** 0 paint, 1 glass, 2 trim, 3 tyre, 4 chrome, 5 lamps, 6 glossy, 7 plain, 8 sticker (its picture has alpha).
- **Paint:** red is how much light, green how glossy, blue how much of it takes the colour of the paint; from the picture, else from the colour.
- **Glass:** light, reflection, how dark.
- **Lamp:** the kind in the lower 5 bits (24 tail and brake, 4 and 5 indicators left and right, 8 reverse), the colour in the upper 3 (0 red, 1 and 2 amber, 3 white, 4 xenon).
