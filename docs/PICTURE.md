# How our picture is made

Styles, light, edges, frame generation, moods. The order of a frame and the names of the files: `engine.md`, "Build and code". The longer plan: `GRAPHICS.md`.
After every change: `python ../compare/shots.py` (Original and Console must stay at 0.0000), and the skill `redsf-picture`.

## Modern

The user's wish (2026-12-26): "a game that looks as it should in 2026", with rain, storms, night and a car that floats. Verdicts so far: "water too repetitive" (rewritten since), patches in the storm sky, a night in rain that was too dark and smears from frame generation (all three fixed 2026-12-27, not seen by the user yet).

**2026-12-27, after "washed out" and "bleached floor" from Discord:** measured beside the game at seven places, the middle of the picture was up to twice as bright as there and black was grey. Now: less light in the haze near the camera (`air()` in `light.comp`, `shaft.comp`), a steeper curve, deeper colours and a darker day (`modern()` in `post.comp`), rain clouds with shape, darker leaves against the sun, no dry square under a car in the rain (`shade.comp`), thin bars between panes and flat signs in the relief of walls (`relief.rs`). Original did not change by a pixel. Not judged by the user yet.

**2026-12-28, the square shadow in the film on YouTube** (found by the user): the filter of the light (`calm.comp`) carried old light along with the car in a rectangle around it, so a dark square moved over the road. Now what it remembers there is held near the light of the pixels around (0.08 ms at High, 0.2 at Max, 2560x1440). Original did not change. The film that is online still has it; only the user can replace it. Checked at four moments of `c-lines-storm.film` (`--film … --still 6.0,6.408,6.8,7.2 --draft`): the same program twice gives the same picture, old against new differs only in that rectangle, no trail behind the car.
**Seen from high above** (Shift, 2026-12-28): the clouds count the eye as at most 600 m high (`clouds.rs`, `veil()`), otherwise the sea was white from 6 km.

**2026-12-28, the user's list** (procedural noise, normal and roughness maps, ambient occlusion, HDRI sky, soft shadows, planar reflection, subsurface scattering, particles, volumetric light, better motion blur, colour grade; "skip what repeats"). Not judged by the user yet, only Modern; Original and Console did not change by a pixel.
- *Skipped, because it is there*: noise (`road()`, `hills`, clouds, waves), normal and roughness maps (`maps.rs`), ambient occlusion (part of the traced light, a second one would darken twice), the sky in HDR (`sky.rs`, also the light for rays), soft shadows (a ray to a random point of the sun or lamp), reflections (rays, right for every surface, where a planar one needs a flat mirror).
- *Motion blur* (`lens.comp`, `smear`): the fastest movement is found in tiles of 1/28 of the height (`tiles` in `render.rs`), then each pixel is blurred along its own movement and along the fastest one near it. A moving car now dissolves into the road at its edge; the player's car stays sharp. **`--shot` never shows it** (its last picture is of a standing moment): use `--film films/c-lines-day.film --still 6.0 --draft`.
- *Colour grade* (`GRADES` in `render.rs` and `post.comp`, `grade=0` to `4`, menu "Colour grade" under "Colours"): Natural (as before), **Warm film (default)**, The seventies, Thriller, Silver. Only with the picture "Modern".
- *Headlights in the air* (`beam`, `beams_` in `shaft.comp`): at night, for the player's car (with a shadow ray to the city) and up to 11 others, stronger in rain, snow and fog. The first try drew a column up to the sky; the light now ends just above the beam.
- *Skin* (`flesh`, `under` in `light.comp`): light that goes through skin, a soft red edge of the shade, ears and fingers against the sun. Skin is told from clothes by its colour, because the game keeps both in one picture: a brown thing may be taken for skin. Seen only close up.
- *Smoke* (`smoke.vert.rays`, `smoke.frag`): it fades where it meets the road (the hard line is gone), is darker in the shade of houses, shines against the sun and takes the light of street lamps. *Sparks* (`strike` in `smoke.rs`, `spark.*`): from hits against walls, cars and things on the street, also in films; they light nothing around them. Since 2026-12-28 in every style, because the game has them (`Collision_Car_Sparks`, `prop_sparks` in `SfxParticles.fchunk`), like the *dust* where a thing breaks and where the car comes down (`Smoke::dust`: the game's `prop_dust`, `Landing_dust`; how much is ours).
  **The game's own sparks** (2026-12-28, the author of pull request 3: "after hitting cars, houses and other things", with a film of the game; not judged): orange drops for 0.15-0.35 s and, longer than anything else, dotted yellow streaks that fly 30-50 m/s for 0.04 s and are seen for 0.1 s more; their numbers are in the file (`FORMATS.md`, "Effects"). With them fly bits of metal, and glass of the lamps after a hard hit (`debris.rs`). How many and which way: the game's since 2026-12-31, `tasks/crash.md`.
- Card at 2560x1440, driving, 36 cars and people, before → after: High 7.24 → 8.27, Ultra 10.01 → 10.45, Max without DLSS 5 14.09 → 15.01, Ultra at night 12.59 → 13.15 ms. The blur itself 0.2 → 0.6 (Max 1.0) ms; the rest of the difference at High is not explained (measured once).

**Rules:** keep the warm, hazy mood. Roads and pavements are dry in dry weather; they may be wet only in rain and storm. Effects must be visible from the chase camera.

| Part | Where | Notes |
|---|---|---|
| time of day | `sky.rs` | day, afternoon, golden, sunset, night (moon at 34°). A mood of the game changes it as much as it differs from the clear day |
| night | `light.comp`, `common.glsl`, `glow.*` | stars, street lamps from the city's objects (`map.rs` `lamps()`) that throw shadows (below), headlights and tail lights (`own()`), lit windows (`room()`): only facade tiles that have real glass, 545 of 1024, chosen in `relief.rs` |
| windows | `room()` in `common.glsl` | rooms behind the glass, with walls, lamps, furniture and people; from afar an even colour |
| paint, road | `surface.glsl` | flakes and clear coat ("Natural car paint" below), chrome; used asphalt (`road()`: darker places, oil, cracks), dry |
| lamps in the air | `shaft.comp` | at night street lamps light up the haze and the rain |
| rain | `rain.rs`, `rain.*`, `wet()` in `light.comp` | drops, a film of water under the open sky, puddles where the ground is flat and low, streaks of lamps. In slow motion of a film the drops and flakes get shorter with the pace (`slow`) |
| storm | `Storm` in `render.rs`, `bolt()` | lightning with a direction and strength, wind, higher waves |
| rain and thunder | `sound.rs` | synthesised; thunder comes later when it is far |
| sea | `water.rs`, `waves.glsl`, `sea.*`, `waves()` in `light.comp` | 10 long waves (`LONG`), the same in the picture and in the physics, plus 6 sizes of small ones. Foam, wake, rings of rain. Written again on 2026-12-27 after the user's verdict "it repeats terribly, the waves cross, from afar it looks very bad": all waves go with one wind (`WIND`, spread up to 35°), their tops are sharp (`exp(sin)`), and what is smaller than a pixel turns into roughness, so from afar there are patches of wind |
| floating | `Vehicle::float`, test `floats` | the car floats, rights itself and can be driven slowly (24 km/h after 10 s of throttle) |
| spray | `smoke.rs` `spray()` | behind the wheels in the wet |

- **Noise removal** (`calm.comp`; measured 2026-12-27). `--truth N` after `--frames` stops the moment and takes the mean of N frames without smoothing: what a denoiser should get. With `DSF_SHOW=3 --plain` the pictures can be subtracted (road and walls; on the body of the car the reference itself smears and says nothing).
  The past of the light from around is kept in 32 bits: in 16 small additions got lost and the light came out too dark. Mean error of 255 at place 1: driving 2.05 → 1.73, standing 1.42 → 1.04, for about 0.04 ms.
- **Neural denoiser** (`regen.rs`, `regen.comp`, `neural=1`, in the menu under every effect only when the library is there; **off by default**): AMD's FSR Ray Regeneration 1.2.1 for the light from around, through a small Direct3D 12 device in the same program (`d3d.rs`). The signed `amd_fidelityfx_denoiser_dx12.dll` came with OptiScaler in `nr/`; nothing was downloaded, and without it our own denoiser works. Needs an RX 9000 and Windows 11.
  **It loses to ours**, mean error against the reference: day driving 2.44 (ours 1.73), golden hour at place 4 2.35 (1.42), night 0.29 (0.24), standing 2.5 (1.04); noise stays beside the moving car; light smoothing 0.50 → 1.50 ms. It keeps more edges, for example on the body of the car. The light has one ray for 2x2 pixels, and the network is meant for one a pixel, which would cost about four times the rays (a guess at the reason).
  White noise instead of blue, the true colours and the true change of depth did not help. Not tried: the network for shadows (0.57 ms on an RX 9070 XT by AMD's table; our shadow is already close to the reference) and for reflections (5.3 ms). The user has not judged it.
- **NRD, NVIDIA's denoiser** (`nrd.rs`, `nrd=1`, in the menu beside the neural one when the library is there; **off by default**; 2026-12-28): RELAX for the light from around, in our own Vulkan, on every card with rays. The library is a file beside the program or in `nr/` (`SYSTEMS.md`, "Libraries").
  **It loses to ours too.** Mean error of 255 over the road and walls (sky and the body of the car left out, 1280x720, `--truth 250`), ours / NRD / FSR: driving at place 1 1.35 / 2.22 / 3.21, at place 4 0.99 / 1.12 / 2.79, by night 0.17 / 0.39 / 0.25; standing 1.32 / 1.83 / 3.91, 1.14 / 1.34 / 2.36, 0.16 / 0.31 / 0.27. (Not the same area as in the measurement of 2026-12-27, so the numbers of the two cannot be compared.) Light smoothing 0.27 → 0.37 ms.
  Where it loses: thin things (kerbs, pillars, window frames) take the light of what is behind them, and single dark or coloured dots stay on the road. Fourteen settings were tried (past, rounds, first blur, borders by depth, brightness and direction): none better than 0.05. Always the same pixel of 2x2 (`STEADY`) helped a little: 2.22 → 2.18. Likely reason, a guess: one ray for 2x2 pixels, as with the network of AMD.
  Not tried: SIGMA for the shadows, REBLUR, one ray for every pixel. On a GeForce it works by the same code, not checked there.
- **Shadows of the street lamps** (2026-12-27, not judged by the user yet): one ray a pixel to one lamp, chosen by its share of the light (`oneLamp` in `common.glsl`, `LAMP` in `shade.comp`). The mean over many frames is the share of the light that is not in the shade; `calm.comp` smooths it like the shadow of the sun, and `light.comp` multiplies `lamps()` by it (`lit_`). The first light ray and the lit haze (from High up) ask in the same way.
  Off in Potato (`Style::lamps`). Mirrors still show lamps without shadows. Card at 2560x1440, night street with 30 cars and 30 people, before → after: High 4.58 → 5.48, Ultra 8.23 → 9.94, Max 12.07 → 14.73 ms; mean brightness 56 → 54 of 255.
- **Night, trees and air of 2027-01-01** (the user: "na original w autach chujowo światło jest zrobione w nocy", "nie padają z auta tylko z drogi", "robimy technologie graficzne"; not judged yet):
  - *Headlights* (`dipped()` in `common.glsl`, every look at night): most light just under the horizon, little on the road close by, and a wide part that spills down to the bumper; before, the road was burnt out in front of the car and dark right at it. Tail lights are two and weaker. Original and Console have beams in the air only in rain and snow (`cones()` in `light.comp`, eight places on the way for each own lamp, four for the other cars, no noise), and bright light fades instead of ending in a white patch (`knee()`).
  - *Street lamps* (`Map::lamps`): 9402 instead of 7956. New: posts with two arms, lanterns, low posts with a short arm, masts of traffic lights with a lamp above. `check posts` lists every slim post of the city and fails when one of these kinds is dark. After the user's "te lampy wyglądają do dupy" they are no balls of light any more: near by a flat glass of 29 cm under its housing with a faint glow, from afar a point (`glow.vert`, `glow.frag`, every look).
  - *Shine*: in Modern dry asphalt and walls with a real material give the street lamps back by their roughness (`light.comp`).
  - *Trees*: every bunch of leaves has a second one beside it (`more_leaves` in `map.rs`), smaller and turned, from Medium up. Its size for the older looks is 0, so it folds up there; it throws no shadow, because the rays have one city for all looks. Leaves of Modern move in the wind (`swayed()` in `city.vert`), more in rain and storm.
  - *Air* (`motes.vert`): in dry weather pollen in the sun, and by night moths around the lamps, from Medium up.
  - Speed of Original on a weak card: `SYSTEMS.md`, "Original on weak cards, 2027-01-01".
  - *After "co to w nocy za dziwne mgły i chujowe poświaty"*: dry air at night is clear now in every look (`wet` in `shaft.comp` .12 instead of 1, rain .38 instead of 1.7).
  - *Rain* ("to jest mżawka czy ulewa", "to są kreski czy krople"): short streaks, bright at the head and clearer in the middle, no two alike, lit by the lamps at night; a storm has 64000 of them, rain 34000. Modern has drops on the lens (`drops()` in `post.comp`, `Screen::splash`): only with the camera outside the car, they dry under a roof in five seconds.
  - *Seen in the same look over the night*: a bush in the headlights was one yellow patch (leaves take .30 of them), snow before the car was burnt out in Original, exhaust shone in the dark, the lawn of Modern stuck out of the snow as pepper (not drawn in snow).
- **Memory of the card** (`gpu::budget`, `hd::press`): the system says how much the game may have now. The size of the larger textures is chosen by that, and when the game goes over it, what is loaded later comes one size smaller. Both numbers are in the log.
- **Written 2026-12-27, late, not judged by the user yet** (only Modern; Original and Console stay the same to the pixel):
  - *Roads and walls close to the camera* (`rise`, `uneven` in `city.frag`): relief from the game's own pictures.
  - **Real materials** (`maps.rs`, `maps.py`, `src/maps/`, `real()` in `city.frag`, `glint()` in `light.comp`; `maps=0` turns it off, "Real materials (roughness)" under every effect): roughness and small slopes of 7 sets of ambientCG (CC0 1.0): Asphalt031, Concrete048 (pavements), Concrete046, Bricks105, Plaster002, Planks010, CorrugatedSteel005. The colours stay the game's.
    - `WALLS` in `maps.rs` says what each of the 1024 facade tiles is made of, chosen by eye; the ground goes by the names of the game's materials. Grass, earth, sand, cobbles, windows and signs have no map.
    - Joints of bricks and planks and the ribs of metal are taken out of the maps, because the game has painted its own.
    - The sun shines on it as on microfacets (GGX) instead of the game's two fixed powers. Roughness of the ground is raised by 45 % of what is missing to 1: with the numbers of the map a road against a low sun looked wet.
    - **What it gives**: a dry, warm sheen of the road against the sun, seen well at golden hour. From the chase camera with the sun behind or in the shade it is hardly seen (mean change 0.001-0.003 of 1), on walls also up close.
    - Card at 2560x1440, place 1: High 4.38 → 4.45, Ultra 7.97 → 8.06 ms. Not measured while driving in the window. Rays do not see the maps.
  - *Headlights and tail lights of up to 11 other cars* (`beams` in `common.glsl`, `light.comp`): one beam for a pair, one shadow ray for the strongest light.
  - *Traffic lights* (`SIGNAL` in `city.frag`, `Roads::signs`): the lamp that is on follows the crossing; yellow for 2 s after green.
  - *Drivers* (`people::sit`): in cars within 40 m, on the game's own seat markers, both hands on the rim. The grip follows the user's screenshots of the game (2026-12-27): hands high, at about ten and two, wrists lower than the rim, fingers wrapped round it, thumbs across it. The place, tilt and thickness of the rim are measured on each car's mesh (`Car::rim`, list: `check seats`) and the wheel turns with the hands. In the player's car **John Tanner** (the user's wish), his own model from the game (`people::tanner`). Not drawn in the view from inside. Fingers and faces do not move. The body fits each car (2026-12-27, the user saw Tanner's legs under the car): `Car::seat` measures the floor, the wall ahead, the door and the roof on the mesh; the heels stand on the floor, the knees stay inside, under a low roof the driver leans back. `check legs` tries Tanner in every car and the others in the cars of the traffic. To see it: `--traffic 0 --people 0 --portrait hands` (`driver`, `side`, `grip`, `palm`, `legs`, or own numbers `x,y,z,tx,ty,tz,fov`: metres from the middle of the steering wheel, left, up, ahead), somebody else in the car: `--driver 4`.
  - *Tyre marks* (`Marks` in `litter.rs`): the last 3000 pieces, from the player's smoking tyres and from cars that slide after a hit; not in the wet. In every style since 2026-12-28: the game has them (`SkidMarks` in `SfxMisc.fchunk`). *Leaves and paper* (`Litter`): 220 pieces within 42 m, moved by wind and passing cars.
  - *Dust and drops* (`soil.glsl`): dust low on the body, more after driving off the road, rain washes it off; drops on paint and glass in rain.
  - *HDR* (`hdr.comp`, `modern()` in `post.comp`, menu "HDR, brightness of white"): scRGB, highlights up to 900 cd/m2, off by default. **Never seen on a screen**: HDR is off in the user's Windows, and then the driver does not offer the format and the menu says so. The path itself ran without Vulkan errors in a forced try.
  - Card at 2560x1440, place 1, 36 cars and 36 people: day High 4.77, Ultra 8.43, Max 12.40 ms; night 6.03, 10.88, 16.10 ms.
- **Snow** (the user's wish, 2026-12-27; `snow=1`, bit `SNOW`): white ground, roofs and tree tops where the open sky is above (`snowed()`, `open_()` in `light.comp`), two wheel tracks 1.56 m apart in every lane (`city.frag`), own tracks of the tyres (`Marks::wheels`), wind-blown snow on cars but not on the glass (`dusted()` in `soil.glsl`), flakes (`rain.vert`), thick clouds, white ground in bounces and mirrors (`trace.glsl`). It does not change the grip. Card at 2560x1440, place 1, by day: High 4.18, Ultra 6.85, Max 11.13 ms, Max at night 14.09.
- **Rain, storm or snow, only one at a time** (user's wish; the blizzard is the exception): `Style::flip`, `Style::read` and `weather()`; test `weather_and_power`. The storm wins when a file has both.
- **Clouds**: a map of the whole sky, 4096 × 1024, is drawn in pieces, one a frame (128; 64 for the finer clouds), and two finished maps fade into each other. A piece is not a tile but blocks of 8 × 8 scattered over the whole sky: tiles took 2 to 15 ms each, which was a hitch every two seconds (2026-12-29). The cost does not depend on the resolution. On a Radeon RX 9070 (Windows, place 1, 2560x1440) the clouds went from 0.36 to 0.31 ms a frame at High and from 0.42 to 0.56 at Ultra, the longest frame stayed the same: there was no hitch here to take away. After a change of mood or place the whole map is made in one frame (about 30 ms by calculation).
  **Finer clouds** (`finer` in the graphics file, on by itself for Ultra and Max): the calculation as it was, 4.7 ms a frame on a Mac mini M6. Without it, up to High: double steps through clear air and the light looked up at every other point, 1.3 ms, 41 to 47 dB beside the finer ones; the edges of a clump are a little grainier.
  The patches in the storm came from here: a lightning changed the light while the pieces were being drawn. The pieces now always get the calm light (`steady` in `render.rs`), and the flash is added to the finished clouds in `heaven()`.
  A layer at 950-2300 m, wind, shadow on the city. How many and how dark: `set[2]` in `render.rs`; shape: `cloud` in `clouds.comp`. Ideas: A. Schneider 2015, M. Wrenninge 2013; the code is ours.
- **Night in rain** has its own brightness in `post.comp`, and low clouds give back the light of the city.
- The red light behind the car fades out under it; it used to end in a hard line across the road.

### Ground and grass (2027-01-01)

- Grass, earth and rock are photographs of Poly Haven (CC0), cut and balanced by `ground.py` into `src/maps/ground-*.png`, in `city.frag`. The large patches of colour stay the game's.
- `grass.rs`, `grass.*`: tufts of ten blades on the ground whose collision kind is 3, up to 52 m away, in the colour of the city seen from above; snow lies on them. Cost on an RX 9070 at 2560 x 1440 on a lawn, 240 frames, two runs each: Medium 0.15, High 0.17, Ultra 0.27 ms. Not on Potato. `DSF_NO_GRASS=1` leaves it out, to compare.

### Tunnels and wipers (2027-01-01)

- `gloom.rs`: covered at five of six points above for 0.25 s is a tunnel. The headlights come on by day too, and with ray tracing police beacons light walls and street in the game's own rhythm. Without ray tracing the beacons light nothing.
- `wipers.rs` finds the wipers among the loose pieces at the foot of the windscreen, for 34 of 38 cars looked at; they move in the rain in every look. They do not wipe the drops away yet.
- **Water on cars** (`soil.glsl`, the user: "mniej powtarzalna bardziej realistyczna sciekajaca"): three sizes of standing drops, each with its own place, size and life, so no squares show; on sides, windscreens and lids some run down a crooked way, stop and go on, take the standing ones along and leave a film that breaks up. Cars of other paint have other drops. Until 2027-01-01 it was one even grid that slid down.

## Original

The PC game's light, sky, textures and picture; no volumetric clouds, 4x textures, frame generation or DLSS 5. The reference is **the game without any mods** (the user about pictures with mods: "that is not the original art style"). The clean game in free driving uses the mood `ClearDay` and the picture "PC as sold". Each look keeps its own changes; "Put this look back as it came" undoes them.

Measured in the running game or read from its files and shaders, all of it in the code:
- **Shadows** come from things up to 150 m towards the sun, counted from a point 30.5 m in front of the camera, and up to 225-425 m in 13 fields of the city with tall buildings (`shadows.lua`). They fall only on the ground and pass into the baked ones between 42 and 60 m; houses, trees and posts have only baked light. Wires cast them as full strips, nets with an alpha threshold, stickers on walls do not. `g_shadowDepthOffset` is 1.53 m for the car, 0 for the city.
- **Paint and glass** reflect the scene of the last frame (`shown` in `surface.glsl`). The reflection is multiplied by (a*sun + b*ambient + 0.25)*`vehEnvmapmultiplier`; a and b are 0.75 divided by the brightness of the mood's sun and ambient. Lamps: `vehColourBoost`. Windows: `envmapmultiplier`.
- **People** (2026-12-28, not judged): those of the street have the picture times one row of the palette, chosen by alpha; light: sun · min(2 · green of the light map, 1) + sky · red, no highlight (`character_globalsplit.fchunk`, 0x50A8). Tanner and the people of the story have a normal map and a highlight of power 32 (`character_global`, 0x1700C). A head may lie in another field of the 4×4 sheet than the body: it was black or a wrong face before. The models have levels 1, 8, 4 (about 270, 620, 1800 triangles); the best one is used.
- **Cards without rays** get the shadows of the sun from a map of depths (`shadow.rs`), thrown by the same things as with rays, by the game's rule above; 0.76 ms on an M1. Before, an M1 had none of them. The dark spot lies under every car.
- **The shadow under the car** is a picture from the game (`SfxMisc.fchunk`, `001225264199ae21`). The rule for the size of the four darker spots under the wheels is mine.
- **Sea** (`ripples` and the WATER branch in `surface.glsl`), 2026-12-27: the picture of the water is one photograph of the bottom of the whole bay, laid once over the world, not a tile. Over it drift two maps of waves, 10 and 167 m wide. Sizes, paces and the strength of the mirror are the constants the running game gives to its program `water/sea_01`. Difference 0.011-0.012; before, with our own guess, 0.060.
- **Lamps glow by day**; a standing car keeps its brake lights on.
- **Haze** is worked out at the vertices and cut to zero there, so large triangles under the camera have more of it (`deep_`). It grows linearly with distance.
- **Glow** adds up three smaller sizes (320x180 to 80x45), in each a vertical and a horizontal blur (`cross_`). Its tint is one number for all three colours.
- **The sky hides** everything beyond about 8.5 km. The game draws distant hills into narrow strips, a little late, so their ridges are a few pixels off there; this is not copied.
- **Front sides only** (`rs_cullmode` 0) for all city materials. **Patches and signs on the road** take the sun without an angle. **Billboards**: 0.7 * texture + 0.03. **Leaves and grass**: normals are not turned; grass does not depend on the direction of the sun.
- **Mask of small detail** (`detailedMapMask`, 171 materials): 95 cut-out materials have the mask and the gloss in the red channel and their own `g_hSpecularIntensity`. Detail by place in the world only on `roads/`, `terrain/`, `rooftop_*`, `trees/tree_branch_01`. 18 materials with `g_vec4TintColour1_Alpha` multiply by the vertex colour.
- **Texture filters**: MARP entries `ss_*`; sampler number at +4 (`fdb50002` colour, `f4266a21` second colour, `3f28495a` lines), value at +8. Trilinear without anisotropy by default. Car: GLOBAL_Chassis and GLOBAL_Glass anisotropy 8 and -1.0, Chassis_Simple 4 without mixing mipmaps, <car>_Chassis 8 without mixing, <car>_Lights 4.
- The picture is moved by half a pixel right and down (D3D9). `g_zbias` = 1 % closer in depth.
- **Car from outside**: only the outer mesh. The set with mask 8 of part 0 casts the shadow, without wheels. Ambient = 0.6 + 0.4*r of the light map, distant sun = 2*g.
- **Mean brightness**: logarithms at 640x360, then 128x128 down to 1x1, 5 points each time; weight of a point in 128x128 = 0.2^7 * 2^(common bits of x and y).
- Edges: FXAA; the game uses MLAA after the brightness curve.

## Pictures and moods

- **Night, rain, storm and snow in Original and Console** (the user's wish, 2026-12-27: "as if it had already been in the game"). The game has none of them, so nothing here is measured against it: made with the means of 2011. `Style::older` in `render.rs` holds the light, sky and haze; `light.comp` without TRACE adds street lamps, headlights, lit windows and a wet road that mirrors the last picture (`lit()`, `soaked()`); fewer and longer streaks of rain. A storm (added the same day) has darker light, thicker haze and lightning. No other times of day here.
  Works without ray tracing too (the light map tells where there is a roof). By day in dry weather nothing changes: `shots.py` 0.0000. Card at 2560x1440: day 2.28, night 2.49, rain 2.76, snow 2.68 ms. Drivers in cars are drawn only in Modern.
- **Console**: colour table, full grain and dark frame, as with "PostProcess Enable v1.5". A style of its own since 2026-12-27. **PS3, fine grain**: the same with a tenth of the grain. **PC as sold**: none of them.
- 19 moods read at the start from `moods.lua` and `SfxMisc.fchunk`. The sky of each comes from `moodgroups.lua` (`MOODS` in `media.rs`): "Coma" has "Dreamy", "ClearDay" has "ClearDay2".
- The sky is mixed with `vBlendingTargetColour`, multiplied by 2 to the power `SkyParameters_fDbgExposureControl` and made greyer by `saturationDesatScale` (0x595260 and the shader `Sky_PS`).
- Not used: shafts of light from the moods, the stronger vignette of "Awesome". It is not known when the game uses the `_NV` moods.

## Frame generation, FSR 4, DLSS 5, 4x textures

**Frame generation**: the picture halfway between two frames. Instruments are drawn separately on both. It costs one frame of delay. The menu ("Smoothness") switches it and chooses the method (`frames=0` to `3`; asked for by the user on 2026-12-27, not judged yet):

| Method | How | Card, 2560x1440 | Pixels off by more than 30 of 255: straight, turn, fast, night |
|---|---|---|---|
| 0 Frame blend | `flow.comp`: both pictures laid over each other; everything that moves is double | 0.20 ms | 4.5, 2.2, 8.2, 3.3 % |
| 1 Optical flow | `flow.comp`, own: movement found in the pictures alone, 7 levels; also follows shadows, reflections and smoke; ragged edges on the car at 150 km/h | 3.0 ms | 1.1, 0.7, 3.6, 0.8 % |
| 2 Motion and depth | `scatter.comp`, `between.comp`, own | 1.02 ms | 0.9, 0.7, 3.4, 1.2 % |
| 3 **FSR** (default) | `fsr.rs`: AMD's network, FSR frame generation 4.0.2 | 2.00 ms | 0.9, 0.5, 3.0, 0.7 % |

The error is against the true frame of the same moment, 1600x900, TAA. FSR is the closest in all four. Without the library method 3 becomes method 2. More than one picture in between (the library can make up to 4) is not written: the window shows one.

**FSR 4** (`fsr.rs`, `fsr.comp`; "Anti-aliasing" in the menu, `edges=3`, chosen by `edges=auto`): AMD's network 4.1.2 for smooth edges and drawing smaller, the default in Modern when the library is there, else TAA. Visibly sharper than TAA on the pavement, walls and columns: at 67 % it looks better than TAA at 100 %. 2560x1440, driving, Ultra:

| Drawn size | TAA, whole frame | FSR 4, whole frame | only the edges: TAA, FSR 4 |
|---|---|---|---|
| 100 % | 8.4 ms | 9.4 ms | 0.2, 1.2 ms |
| 67 % | 4.6 ms | 5.3 ms | 0.2, 1.0 ms |
| 50 % | 3.3 ms | 3.9 ms | 0.2, 1.0 ms |

- Both libraries are AMD's own signed ones from `nr/OptiScaler`; nothing was downloaded. They run in Direct3D 12 (`d3d.rs`, the same bridge as the neural denoiser). `DSF_FSR=1` writes which version runs. A Radeon before the RX 9000 gets FSR 3.1 from the same files (by AMD's documentation, not tried).
- Settings saved before 2026-12-27 keep TAA: choose FSR 4 in the menu once.

**Motion and depth**, the details:
- Every pixel first says where it was half a frame ago (`scatter.comp`), which holds up for thin bars. Car numbers of the last frame are kept (`id_old`). Smoke is mixed by how much it covers. The edge of the car's shadow moves with the car, but not in rain or at night, where it cut out ragged patches.
- Against true frames of the same moment (4 cases, 1600x900): pixels that differ by more than 30 of 255: 0.5, 2.9, 1.2 and 1.4 % (before 0.7, 3.5, 1.2 and 1.4). Thin dark lines remain beside the bars of the bridge railing at 100 km/h.
- To try it: `--style "twice=1" --between m.png --shot r.png`; the true frame of the same moment needs half of `--every` and `twice=0`.

**DLSS 5** (`nr.rs`, `send.comp`, `tone.comp`): on a Radeon it is **OpenNR**, because NVIDIA's does not start there. The engine gives picture, depth and movement to `dsf-dlss5-helper.exe` (MIT, from dsf-enhanced), which runs the network and FSR 4.
- Files are in `nr/` (1.2 GB, not in the repository; another place: `DSF_NR_DIR`). The OpenNR libraries are unsigned and nobody has checked them. When something is missing or fails, the picture stays as it is and the window's title says why; log: `nr/helper.log`.
- **Strength** in the menu, 0.25x to 10x (`dlss5power` in the settings, `POWERS` in `render.rs`): how much of the network's change is kept. Checked at 100 % and 150 % (mean change 2.5 and 3.9 of 255). Lower values use the same formula but could not be checked, because the network serves **only one program at a time** and the user's window had it. Above 1x the change bends towards black and white instead of being cut off (`tone.comp`). Looked at: 1x, 3x and 10x; at 10x the edges of the car become ragged.
- At 2560x1440 the network takes 7 ms, about 10 ms with the transfer.
- **Which model** (0.8.2-opennr, 2560x1440, place 1 by day; four views looked at: day, golden hour, night in rain, driving). The pictures are hard to tell apart; the difference is the mean of 255 from the full model by day, where no network at all is 5.7:

  | Model | Network | Difference | In `[DlssNr]` of `OptiScaler.ini` |
  |---|---|---|---|
  | **small, optimized: the best choice** | 5.9 ms | 2.9 | `MochizukiExperimental=true`, `MochizukiOptimizedLayers=3` |
  | small (on now) | 6.8 | 2.9 | the default |
  | int4 Ultra Performance, Performance, Balanced, Quality | 9.2, 9.4, 9.8, 10.2 | 1.3, not compared, 1.1, 1.0 | `MochizukiInt4=true`, `MochizukiOptimizedLayers` 3 to 0 |
  | full | 11.8 | 0 | `MochizukiOriginalModel=true` |
  | danielblnc | 14.1 | 2.6, odd stars in the tail lights | `NrBackend=daniel` |
  | lmxxf small, full | 8.0, 12.1 with the transfer (small, optimized: 7.4) | 3.0, 3.0 | `NrBackend=lmxxf`, `LmxxfFitLarge=true`; it works inside at 1080p and refuses a larger picture without that switch |

  0.8.2 is no faster than 0.7.1 with the same model. Optimized models make their weights at the first use (about 7 s; sometimes the helper ends and the second start works). With the user's own look settings small and small optimized differ by 0.8.
- Version 0.8.2 is **in `nr/` since 2026-12-27** (the user's word), with the optimized small model. Sources, 588 MB, ask before downloading again: OptiScaler-0.8.2-opennr.zip (github.com/MatheusFerreiraS/OpenNR-OptiScaler, GPL-3.0) and, from huggingface.co/datasets/zmodelerlover/amd-nr, mochizuki-0.8.2-opennr.zip (MIT), and only for lmxxf native-game-tiled-assets.zip and lmxxf-weights-small-1.zip. The weights are made from NVIDIA's models: never into the repository or a release.
- A copy of `nr/` for tests must not lie in the folder `TEMP` points to: OpenNR then takes the helper for a part of itself and does nothing.

**Natural car paint** (2026-12-30, naymapl: grey, silver and the orange car look plated with chrome in the shade): two causes, both ours. `light.comp` gave paint three quarters of the sun's highlight in full shadow, and the metal flakes showed the sharp mirror picture. Now the highlight follows the shadow and the flakes show the light around, with a fifth of the mirror. Later that day in two steps by the user's eye: "should be more matte and reflect less" (the clear coat 2 to 22 % instead of 5 to 100, half of it blurred, the sun's glint 0.3, the flakes half), then "too matte, something in the middle", which is what stands now: 3.5 to 53.5 %, a quarter blurred, glint 0.6, flakes 0.42 instead of 0.55. Nine pictures of cars in sun and shade looked at; windows and chrome trim as before. Switch `lacquer` (Graphics, no matter of the level, on by itself); off is the picture as before (58 to 61 dB, as far apart as two runs). Seen beside the old one on six cars at three places; Original unchanged.

**Parallax of the walls** (`city.frag` `wall()`, `relief.rs`): a ray through the height map, 22 cm deep, with its own shadow. A switch of its own since 2026-12-27 (`relief=0`, "Depth of walls" under every effect).

**4x textures** (`hd.py`, `hd.rs`): 474 files in `hd/` (2.3 GB, not in the repository), Real-ESRGAN. Read while driving; 0.5-0.7 GB more memory of the card. The difference is visible up close and small from the chase camera.
`python hd.py` makes the missing ones. At full load it crashed the user's graphics driver, so it works in small batches with pauses.

## NVIDIA cards (written 2026-12-26, not tried on a real GeForce)

- Needs Vulkan 1.3 (GTX 900 and newer). Modern needs ray tracing; without it the picture is the original one. On a slow card: Potato in the menu. Memory: about 1.3 GB at 720p with Potato, 2.5 GB at 1440p with High (2026-12-28).
- Choice of card (`gpu.rs`): a separate one before a built-in one, with ray tracing, with the most memory. `DSF_GPU=nvidia` (a part of the name) forces another.
- **"DLSS 5" in the menu on an RTX 50 is NVIDIA's**: `nr/` must hold only `dsf-dlss5-helper.exe` and `nvngx_dlssnr.dll` (from where: `docs/dlss5-dlaa.md` of [dsf-enhanced](https://github.com/xob0t/dsf-enhanced)), without the OpenNR files.
- There is no DLSS upscaling, DLAA or Reflex. Anti-Lag 2 does nothing on a GeForce.
- Checked on an RX 9070 without AMD's extensions (`DSF_NO_AMD=1`) and with the profile `VP_LUNARG_desktop_baseline_2024`: 0 errors, same picture. The way of the picture to DLSS 5 and back (`DSF_NR_TONE=1`): mean difference 0.7 of 255.

## Good to know

- **TAA** (`still.comp`): what comes out from behind the car or a closer thing starts anew (`hidden`), so nothing trails behind the car; the age of each pixel is in the alpha of the picture.
- **Lit windows** (`room` in `common.glsl`): the direction of a wall goes in steps of 5 degrees. Taken as it is, neighbouring pixels landed in different rooms and the windows flickered.

## Still missing

- Relief of roads and walls close to the camera comes only partly from the game's pictures.
- HDR is written but was not seen on a screen. The neural upscaler of FSR 4 is not there.
