# Driving and life in the city

Physics, damage, the ram, traffic, things that fall over, sounds, weather on the car. How the game does it: `../physics/README.md`, its code: `../code/README.md`.
After a change in `vehicle.rs`: `check game`. All tests: `python ../test.py rust`.

## Physics

The game is the reference. **After every change in `vehicle.rs` run `check game`** (1 s): it plays three recordings beat by beat with the whole state from the game, then stretches of 1.5 s, and checks the road under the wheels. Limits are in `LIMITS`. `check hits` checks hits against walls.
Formulas: `../physics/README.md`; functions have the same names in `vehicle.rs`. Added on 2026-12-26 from the game's code:
- **Engine torque** (0x8BEE70): a speeding engine leans the car, p512 is the direction of the shaft. Confirmed on recordings: the roll error (90 %) fell from 29.0 / 26.3 / 6.1 to 9.6 / 6.7 / 2.9 °/s².
- Clutch (p569, p570), balance in reverse and with the handbrake (p349, p350), soft ground (0x8B8110, p519-p521, p526). Read from the code; **the recordings do not check them**, because both recorded cars have default values here.
- **Wheels on the screen** (0x873B00, data from 0x874EA0; `carmodel.rs`): leaning steering axis (p585-p587), camber (front p588-p590, rear p591-p593), solid axle when the second number is negative, sideways bend of the tyre (p595). The game also lifts a leaning wheel, in some cars by 9 cm; this is left out because the wheel would hang above the road.

## Damage

Code: `damage.rs` (force, parts, hinges, falling off), `cars.rs` (`Panel`, `Bend`), `carmodel.rs` (`Model::dent`), `surface.glsl` (`scratch`). R repairs and puts the car on its wheels, T repairs and goes back to the start. What it does to driving: "Boost and state of the car".
Without driving: `ReDSF.exe --shot p.png --car 62 --place 2 --look "2.2,-0.25" --hit "0.3,0.3,2.3,0,0,-1,22" --then 200 --hurt` (place and direction from the car, m/s).

**Read from `Driver.exe`** (not checked in the running game):
- Hit (0x89E9B0): nothing below 0.5 m/s; x = v · 0.074568 (1 at 30 mph), x² above 1; damage = 0.05 · x · 1.15 (not a car). From below and from the roof a factor down to 0.3 (0x8816A0). The car's sum is in 0x881A00, a wreck at 1.
- Share of parts (0x8858F0): reach = size of the car in the direction of the hit · (sum + 0.01) · p138 · 1.5 (glass · 1.5 more), falls as 1 − (distance / reach)², a part gets it 4 times. Each part has two numbers, right and left (0x89DCF0).
- Glass: 3 states of cracks at 0.15 / 0.3 / 0.6 of both sides together (0x89B070), one above the other in the texture, 0.25 each.
- States of parts (0x89DE20): 2 loose, 3 hanging, 4 fallen off. Bumpers and boot from the car's sum 0 / 0.4 / 0.75, bonnet 0.1 / 0.75 / 0.97; one hit raises the state by 1 (above 0.25) or 2 (above 0.6). Doors and wings only bend and fall off at 0.97.
- The dented shape, hinges and bodies of parts are in the cars' files (`lib/driversf-forza/research/damage.md`, `upvh.md`).

**Mine:** movement of loose parts, flight and rest of fallen ones (they do not hit the car or walls), mirrors and spoilers falling off, strength of scratches and colour of bare metal, one hit from several touching points at once.
**In the game, not in ours yet** (2026-12-28, read in `Driver.exe`; hinges and the meaning of the numbers found by driversf-forza, MIT, `damage.md` and `handling.md`):
- 0x3444 (p501) multiplies every blow that the car takes; no car changes it from 1. 0x344C (p503, 0.9 in 145 of 150 cars): from this sum on the engine burns, from 0 to 1 at a wreck (+0x11EC).
- 0x3450 (p504, 1 in 40 cars, 0.5 in 26, others between): the most that the front structure (role 37) gets. Two bits of a part's flags (+0x10, bits 22 and 23) keep it out of hits on the other end of the car, or let them count by the place along it (0x8858F0).
- **Hinges** (0x89A8E0, 0x89AAE0): turning force = angle from rest * spring + speed * damping + wind (only above 10 m/s). The car's file gives its own spring and upper stop (counted in all 150 cars: the same as below in 9 of 10, some bonnets and boots stop earlier); doors open with 2 rad/s and stop when shut.

| Part (role) | Spring | Damping | Wind | Turns, degrees |
|---|---|---|---|---|
| bonnet (4) | 24 | 1 | 2 | -44.1 to 32.4 |
| boot (5) | 15 | 8 | 0.1 | -44.1 to 32.4 |
| doors (31, 32, 52-57) | 0 | 9 | 1.5 | -44.1 to 0 |
| wings (33, 34) | 0 (without the file 3000) | 90 | 0.5 | -4.5 to 0 |
| bumpers (35, 36) | 4000 | 90 | 0.1 | -1.8 to 7.2 |
| small parts (0) | 20 | 9 | 0.5 | -44.1 to -36 |
| the rest | 0 | 9 | 1.5 | -44.1 to 32.4 |

- **A hanging lid falls off** (0x8716E0) when it is pressed to 0.8 of its way for 0.2 s. A part weighs 20 kg for each m³ of its shapes, at least 5 kg. A hanging mirror is a pendulum in a box (p571-p582).
**The wheel after a hard front hit** follows its arch (`arch` in `carmodel.rs`), only in the picture. Open: does the game move the wheel, and does it dent so much? At a sum of 0.51 the whole left front already has 1.00 here. Suspects: the factor of 4, the reach, the limit p504 and the two bits above. Find it with `first_calls` (`../code/README.md`). To see ours:
`ReDSF.exe --size 1600x900 --car 62 --place 2 --look "-1.57,-0.05" --hit "0.6,0.3,2.3,0,0,-1,40" --then 200 --hurt --shot p.png`
**Missing:** dents from the game's sheet as normals (RGB of `00122b6db3fa1227`, flat = 126, 87, 255), dirt, a test in `check`.
**Not checked:** crashes in real driving, parts lying on the road, other cars, frame time at the moment of a hit.

**Bent metal and dirt from the game** (2026-12-28, not judged): the sheet `00122b6db3fa1227` holds the directions of dents for every kind of panel, its alpha the scratches. `dents()` in `car.frag` bends the light by it, as strong as the panel is hurt (times 1.6 at most to the full sheet: ours), in every style. A whole car does not change. The sheet `001251560b05e528`, laid out the same way, says where dirt gathers; so far only Modern has dirt. Seen on two pictures (`--hit`), not beside the real game.

## Boost and state of the car (2026-12-27, not judged yet)

Code: `boost.rs` (the bar), `vehicle.rs` (`blast`), `hud.rs` (`bars`), `Smoke::fumes`. Key: Shift, a new press for every start.

- **From the game's scripts** (confirmed on the files): bar 100, start from 10, 60 points a second, so 1.65 s; back at 7 a second below 15 points, 9 above, 11 at 100: full again in 11.6 s. It ends in the air after 5 m. The game's upgrades (bars of 120, 140, 160 that last up to 5.7 s) are left out.
- **From `Driver.exe`** (0x8BBE30, 0x8BEE70, 0x8BD170; not checked in the running game): engine torque x (1 + 1.5 p), grip x (1 + 0.2 p); p shoots up to 1.5 in two beats, holds at 1, falls in two. `topSpeedIncrement` (2.5) is multiplied in, but no reader was found; the speed limiter stays as it is.
- Challenger from 72 km/h after 1.65 s: 98, with the boost 115 (test `faster`).
- **State of the car**: the yellow bar is 1 - `Damage::total`. Above 0.9 the engine has 0.8 of its torque (the game's). At 1 the car is a wreck.
- **Mine:** a wreck does not pull at all, smoke from 0.75, the hiss of the boost, the wider picture (the 2 m back are the game's). R repairs and fills the bar.
- **Missing:** the upgrades, the boost and the ram in films.
- For pictures: `--boost`, `--fuel 40`, `--worn 0.85`.

### The ram (2026-12-27, not judged yet)

Code: `Ram` in `boost.rs`. Key: Left Alt, hold and let go. Numbers from the script `ramability.lua` (confirmed on files); the mechanics from `Driver.exe` (0x7AB5B0, 0x7AAE50, class table 0xE2D920; read, not measured in the running game).
- **Holding:** 20 points at once, then 8 a second; full after 1.5 s; needs 5 m/s. While it charges the car gains up to 7.5 m/s. An empty bar lets go by itself; 5 m in the air, the sea or a wreck cancel it.
- **Letting go:** up to 30 m/s more at once, for up to 0.4 s; turning and sliding sideways die out by a tenth each 1/120 s. Then the "parachute" (up to 1 s) brakes the car, so that it ends about where it would have been anyway plus 5 m.
- Challenger from 72 km/h, full charge: 110, thrown to 218, 60 km/h after the braking (test `thrown`). The strong braking after a miss is the game's.
- A hit car is damaged 1.2 times harder (`targetDamageScale`). The ramming car takes no damage during the throw: a guess from `damageScale`, which the scripts leave at 0.
- **Mine:** the hiss, the wider picture, the size of the camera's move. **Left out:** the shaking camera, 1.2 times the tyres' grip while braking (guess), the ban on starting in a drift, the cancel at 1.5 m of height.
- For pictures: `--charge 88` (held for so many `--frames`), `--ready` (held in `--steps`). `--place 5 --traffic 40 --other 5,2.4,-7 --ram 21 --gas 1 --charge 88 --frames 108` shows a hit.
- Seen on the way, not repaired: smoke of the tyres ends in a straight line where its pictures cut the road.

## Traffic and people (2026-12-27, not judged by the user yet)

`roads.rs` (the game's road graph), `traffic.rs` (cars), `pilot.rs` (the program's own driver for films, `../film/README.md`), `people.rs` (people), drawn by `CarPainter::others`. How many: menu, "Weather and traffic" (up to 60 each, 36 to begin with); kept in `sound.txt`.
- **From the game:** roads, lanes, pavements, which roads meet; the 14 models of its set "Free Drive"; 73 people with faces, clothes, colours and skeletons.
- **Ours:** how the cars drive (the "intelligent driver" model, crossings are reserved, two green phases of 10 s), blows between cars, the walk. The game's own animations (AGRA in `character_global.fchunk`) are not read.
- Nobody can be run over, as in the game: people jump aside.
- **Cost** at 2560x1440, Max, 36 cars and 36 people: 11.15 → 11.58 ms a frame; loading 0.75 s longer.
- **How many cars in one picture:** every car has its own materials in the frame's list, 64 numbers each (`dress` in `carmodel.rs`), with its paint, its lights and the light map it stands in; `Piece.car` is 1 + its first material. People are material kind 4: two bones move a point (`car.vert`), the rays see stiff pieces.
- **Changing lanes and overtaking** (`think` in `traffic.rs`): only into lanes of the same direction, after 0.8 s of the indicator; also around something that stands in the way. On roads with one lane a way (13 of 408 km) nobody overtakes.
- **Dents** (`crumple` in `main.rs`, `Model::twin`): the rules of the player's car, but a blow counts for more (`SOFT`, mine: by the game's scale one hit at 120 km/h was hardly seen). Takes keep them (`DSFT2`; `DSFT1` is still read).
- **Indicators** on the game's own lamps; the brightness is mine. Traffic lights show the right lamp in every style.
- **Ramp truck** (model 298, `Deck` in `traffic.rs`): one drives up its back and jumps off, also while it moves. The shape of the deck was read from its mesh. The other trucks are only obstacles.
- To see it: `ReDSF.exe --shot p.png --bare --traffic 40 --place 5 --frames 60 --other 3,1.6,-4.2 --ram 35` (camera left, up, ahead of the nearest other car; the player drives into it at 35 m/s); `--truck` picks a ramp truck, `--gas 1`, `--dents 27`, `--blink -1`.
- **How the game does it, for traffic 1:1** (2026-12-28; found by driversf-forza, MIT, the radius, the limit and the carriers read in `Driver.exe` too, the counts are its measurements): every road that comes within **350 m** of the player is switched on whole and its cars appear along its full length, so new cars show up 318-666 m away and vanish at 311-656 m. About **86 cars within 250 m** (77-98 in most looks), 500 at most. Cars hang on carriers that go round each lane by a clock, so the same time gives the same traffic. Ours: up to 60 cars, appearing at 70-230 m, gone at 280 m (`NEAR`, `FAR`, `GONE` in `traffic.rs`).
  **Rare cars**: beside the 14-18 models of the chapter the game keeps up to 10 more (at most 3 cars of each, made 128-256 m away). Their models come from the list of the first of 17 circles on the map that holds the player (`interestingVehicles` in each chapter's `traffic/trafficspoolingdata.lua`): number in the list = N * (1 - cos(r * 90°)), so the first half gets two thirds of the draws; a new model at most once a minute. The draw was read in `Driver.exe` (0x7EB970).
  Where: `traffic` in `../code/names.txt`; the documents of driversf-forza `draw-distance.md` (1), `traffic.md` (which cars, "interesting" cars) and `runtime-traffic-pools.md`: `python ../code/others.py read driversf-forza traffic.md`.
- Police: next chapter. The longest wait at a crossing in `check roads` is 23 s.
- Tests: `check roads [map.png]`. Pictures: `--traffic 36 --people 36`, one person from near: `--portrait 0`, the player's driver: `--portrait driver` or `side`.

## Police (written 2026-12-28, not judged by the user yet)

`police.rs`: the rules, the way through the streets, the wheel. `patrol.rs`: what it does to the traffic, the player, the lamps and the sirens. Switch: "Police" on the page Weather and traffic.

- At most two patrol cars in the traffic. A hit on one begins a chase when it is hard enough (2500 from the front, 5000 from the side, 20000 always: the game's numbers; in which unit the game counts is a guess, ours is N·s). Up to three cars; a new one comes after 5-10 s from at least 100 m away.
- Ends: 100 m away from all for 10 s, or slower than 10 m/s with one within 25 m for 10 s. Both are the game's. Caught costs nothing yet. Going into another car with Shift ends it too.
- Ways (the shortest over the roads), steering, ramming and what a stuck car does are ours.
- **Tested:** `check police` (in `test.py`): 42 of 48 chases reach the player, half of them within 13 s. The test wants 80 %. The sirens and the other new sounds really play and end (`sound::street::single_ones`), but nobody has listened to them. **Missing:** barricades, helicopter, voices, felony that grows, police that sees speeding.

### How the game does it

Read in the game's scripts `gamelogic/felony/*.lua`; the program does the driving (`Getaway`, `Chase`, `PatrollingVehicleManager`).
- **Only a hit on a patrol car starts a chase**, never speed: force 2500 with the player's front, 5000 with the side, and the player must have been the faster one; 20000 always. A weaker hit from 5000 on makes it sound the siren once; a second one while it warns starts the chase.
- **Who chases:** 3 cars, up to 5 (chapter 0 and 2: 2 to 3). Models 265, 269, 271, 280, 302; each has a list of the player's cars that it fits.
- **New ones** come after 5-10 s, at least 100 m away, from behind, from the front or half as often from the side, at 15 m/s; at once when the player's car has more than half of its damage.
- **Escaped:** nobody within 100 m for 10 s. **Caught:** slower than 10 m/s with one within 25 m for 10 s. The chase stays in a circle of 500 m, with a warning at 350 m.
- They attack in groups: a try every 30 s, 2 from behind, 5 from the front. The way the player drives (slides, jumps, the wrong lane, hits) decides how fast they are.
- **Player as the police** (`felonychasedata.lua`): 1-2 cars, the other one drives 35-40 m/s and waits for the player (20-49 m/s), a hit counts 1 to 1.6 times but at most 0.3-0.5 of its state.
- To look further: `python ../code/others.py read felony-rework` (a big mod by other people: patrols, roadblocks, helpers).

## Shift (written 2026-12-28, not judged by the user yet)

Up from the car, over the city, down into another car or back into the own one. `shift.rs`: heights, the camera, which car is meant, hands for the car nobody drives. `above.rs`: what it does to the cars, the streets, the time and the picture. Only facts and numbers are the game's; flight, tilt, signs and lights are ours.

- **Keys** (the game's: `CONTROLS.md`): Left Shift or a click goes up; again, and let go, into the car that is meant. W S A D or the mouse fly, arrows left and right turn, up and down or the wheel height, Z back to the own one. Also in the menu.
- Heights 6, 350, 1500 and 6000 m with the game's speeds; time at 0.2. A car can be chosen at the two lower ones. The eye stays 1.8 m from the houses and out of them; it glides along walls.
- **Another car:** place, direction, speed (faster, by the game's rule), paint and dents stay, our driving takes over with the car's own numbers. The own car joins the traffic, turns back into a lane and drives on; while the player is above, it is driven too. A wreck throws the player up after 2.2 s; 1 s without damage after coming back.
- From higher up the streets are filled where the player comes down, and no car appears where he looks.
- **Tested:** `check shift` (in `test.py`): 798 flights without a moment in a house, closer than 0.9 m to one in 5 % of the pictures; the car that was left 63 times 25 s, 95 % within 0.74 m of the middle of its lane; 24 of 24 cars change hands. Pictures: `--shift level,seconds ahead,right,down,1` (the last number takes the nearest car over): Original and Modern, High and Potato, night and rain, Vulkan errors 0. Nobody has flown it in the window yet.
- The game's mood for every height in Original and Console (`Screen::aloft`; Modern keeps its own light), and three of its sounds (up, down, not possible), not heard yet: 2026-12-28.
- **Missing:** the trail of light on the own car; the big map from 6000 m on; locked cars (there are no missions); height 75 m, as in the single game.
- Seen, not repaired: on one very steep street (sutro_8l_north_01) the car that was left rolled back (it now brakes harder the steeper it stands, not tried on that street again); from 6 km a large white plate stands in the upper right corner in every style, so it comes from the game's files.

### How the game does it

Read in the game's scripts, there called "zap": `gamelogic/zap/system/zapcore.lua`, `zapmodes.lua`, `settings/zapsettings.lua`, `player/localplayer/localplayer.lua`. The program flies the camera: `shift` in `../code/names.txt`, its step is not read yet.

| Height | Metres | Speed, m/s | Change of height, s (two numbers) | Mood | `sky_scale` |
|---|---|---|---|---|---|
| 1 "missile" | 6 | 64.8 | 0.4, 0.4 | Zap | 85 |
| 2 "low" | 75 | 71.5 | 0.4, 0.4 | TopZap1 | 85 |
| 3 "mid" | 350 | 116.2 | 0.4, 0.4 | TopZap2 | 100 |
| 4 "high" | 1500 | 357.6 | 2, 0.4 | TopZap3 | 150 |
| 5 "top" | 6000 | 1341 | 1, 0.4 | TopZap4 | 150 |

- **The story opens them** one after another: 1, then 3, 4, 5; height 2 stays shut in the single game. The radii in the same table do nothing: the program's functions for them are empty.
- **Time** runs at 0.2 while the player is above the cars (online at 1). From height 5 on the big map replaces the small one.
- **Choosing a car:** within 8 m of the ray, let go beyond 16 m; from higher up 14 and 20 m; times 1.2 at height 1, 1.4 at 2, 2.5 at 3. It gets a white shine and a warm disc of light on the road (`zapraysconfig.lua`). A car that is locked shows a sign and plays `ZAP_ZapIn_Unavailable`.
- **Into it:** a car from the traffic leaves its carrier and gets faster: speed * (1 + (1 - (speed - 10) / 30)), so 10 m/s becomes 20 and 40 stays 40. The full model is asked for at once. Sounds: `Play_Enter_Zap_State`, `Play_Exit_Zap_State`.
- **Back to the own car:** a quick flight with the mood RapidZap, then 1 s without damage. The car that was left drives on by itself after 1 s, anywhere it likes, and has a trail of light, so that it is found from above. A wreck throws the player up by itself.
- **To be made:** taking over a car of the traffic (its place, speed and paint, our driving with its own numbers), a driver for the car that was left, the time at 0.2, the heights, the light on the chosen car. A free camera, cars with drivers and the moods are there.
- An example of the order of steps: `python ../code/others.py read kgv-shift client.lua`, a prototype for another game (4 short files, no licence: read, do not copy; its camera is a separate mod that we do not have).

## Things that fall over (2026-12-27, not judged by the user yet)

Code: `props.rs` (hits, flight), `map.rs` (`falling`, `spots`, `parted`, `moved`), `city.rs` (`Loose`, `shove`).

- **Which:** models made only of the materials `prop_*` or of traffic lights, up to 7 m wide and 15 m tall, standing on the ground: bollards, bins, benches, lamp posts, signs, phone boxes, bus shelters, traffic lights. The game has a list of its own in `Driver.exe`; 129 of the 130 models compared stand in it (`../FORMATS.md`, "Props").
- **Ours, not the game's:** masses (from the size, 10-250 kg), what a hit costs (test: 3-4 km/h for a bollard, 3-10 for a lamp post; the game takes 3-6), how they fly. Below 1.5 m/s a thing stops the car.
- They lie where they fell until their cell is read again (farther than 1.2 km). A street lamp goes out. Cars of the traffic knock them over only when they slide after a hit.
- They are drawn by writing their points anew, so the picture, the shadows and the rays need nothing special.
- **Sound:** the game's own, one for each of 26 materials when a car hits a thing and another when it falls (`map.rs`, `prop_kinds`; test `heard`). Things of metal with wood and of plastic with fabric were silent in the test when they fell.
- **Hydrants** (two models, 798 in the city, recognised by eye): water shoots up about seven metres until the cell is read again (`Smoke::jet`). Look and sound of the water are ours. It does not push cars and leaves no puddle.
- **Missing:** films and replays do not show them, no bits.
- To see it: `ReDSF.exe --shot p.png --bare --place 1 --prop 25 --nth 6 --frames 55` (drives into the seventh nearest thing at 25 m/s; `--tall 8`: only so tall ones; `--hydrant`: only hydrants). `--jet 3,9`: water beside the car.

**Indicators of the player's car:** in the menu under Cars, left, right or both; they go out after the turn. Green arrows beside the speed are ours, because old American cars hardly show them from behind. They tick; that sound is ours, none was found in the game's banks.

**2026-12-28, not judged:** a hydrant's water lifts a car that stands on it (11 500 N, ours); what lies on the ground is written into takes and shown in films (older takes simply have nothing there). **Missing:** a puddle round the hydrant, bits that break off, sounds of some materials; masses are still guesses (`Spot::mass` in `map.rs`).

## Tokens, garages, money, the map (written 2026-12-28, not judged by the user yet)

`progress.rs`: what the player has, in `progress.txt` beside the program. `goals.rs`: what happens near a token or a garage. `hud.rs`: signs and the map.

- **Film tokens** ("znaczki" in the user's list: the blue ones): the game's 130 at the game's places, taken within 3.5 m, 2000 each. On the round map only close ones.
- **Garages:** the game's ten with its prices; bought by driving there. Each brings more cars to buy (the game's list and prices), repairs the car and pays 100 a minute. All cars stay free under Cars.
- **The map** (Tab, held): opens out of the round one in 0.22 s, streets from the game's roads, tokens, garages with names, police. How it leans and how far it reaches are the game's (`minimapsupport.lua`).
- **Hints** (the key above Tab): one at a time, about what can be done now. The texts are ours.
- **Pictures:** `--unfold` (needs `--traffic`, which reads the roads), `--hint n`, `--police`, `--chase n`, `--menu garages|shop|mods`.
- **Missing:** the game's own films behind the tokens, challenges, garages' upgrades, money from driving well.

## Sound and music (2026-12-27, not heard by the user yet)

The game's own sounds, played by its own rules: `wwise.rs` reads the banks and plays them, `vorbis.rs` unpacks the longer ones, `sound.rs` tells them what the cars do. Formats and where each number comes from: `../FORMATS.md`, "Sounds".
- **Works in tests:** engine and exhaust of 150 cars (19 of them made of grains), rolling, skidding, knocks of the springs, wind, hits, scraping, pops after letting the gas go, the city around, the menu. `check sounds file.wav [car] [city]` drives through ten situations without a sound card and writes a recording.
- **Mine, not the game's:** the noise of the wind (the game has a model of air), how hard a hit or a scrape is, which of the four kinds of ambience plays where in the city.
- **Missing:** sirens, horns, reverb, tunnels, voices, sounds of missions.
- **Music:** 76 songs of free driving in the game's order, with the artist and the title from the recordings. Menu, "Sound and music"; keys M (on, off), comma and full stop (before, next). A panel shows the song for 5 s. Loudness of both is in `sound.txt` next to the program. No cover pictures of the songs were found in the interface packages (`media/GUI_*.fchunk`, `billboards.sp`, `Fonts`, `NonCityGadgets`: 168 pictures looked at). The "DRV SF" sleeve in the panel is the game's, probably `SocialUpdate_icon`; the buttons are drawn by us.
- `DriverSF.exe` (everything in one) has only the sounds of cars; the music alone is 1.2 GB.

## Weather on the car, blizzard, fog (the user's wish, 2026-12-27, not judged yet)

- **Snow and drops on the player's car** (`Game::fall` in `main.rs`, `soil.glsl`): they gather while it stands under the open sky (snowed under, windows too, in about 80 s of snow or 35 s of a blizzard) and the wind takes them off above 18 km/h, with flakes or drops flying behind (`Smoke::shed`). Snow melts and drops dry when the weather ends. Cars of the traffic have a fixed amount. Drops only in Modern. `--lies 1.2` for pictures. Snow is not slippery: the user's decision.
- **Rain and snow are denser and larger** (`rain.rs`, `MANY`).
- **Blizzard**: the fifth weather, storm and snow together (`Style::blizzard`): flakes nearly level, thick air, lightning, a howling wind (ours).
- **Fog**: menu, "Weather and traffic", five steps (`render::FOGS`, `fog=0` to `4`), in every style and weather. It replaces the switch "Haze" and is kept with the other settings.
