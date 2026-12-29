# Driving and life in the city

Physics, damage, the ram, traffic, things that fall over, sounds, weather on the car. How the game does it: `physics.md`, its code: `code.md`.
After a change in `vehicle.rs`: `check game`. All tests: `python ../test.py rust`.

## Physics

The game is the reference. **After every change in `vehicle.rs` run `check game`** (1 s): it plays three recordings beat by beat with the whole state from the game, then stretches of 1.5 s, and checks the road under the wheels. Limits are in `LIMITS`. `check hits` checks hits against walls.
Formulas: `physics.md`; functions have the same names in `vehicle.rs`. Added on 2026-12-26 from the game's code:
- **Engine torque** (0x8BEE70): a speeding engine leans the car, p512 is the direction of the shaft. Confirmed on recordings: the roll error (90 %) fell from 29.0 / 26.3 / 6.1 to 9.6 / 6.7 / 2.9 °/s².
- Clutch (p569, p570), balance in reverse and with the handbrake (p349, p350), soft ground (0x8B8110, p519-p521, p526). Read from the code; **the recordings do not check them**, because both recorded cars have default values here.
- **Wheels on the screen** (0x873B00, data from 0x874EA0; `carmodel.rs`): leaning steering axis (p585-p587), camber (front p588-p590, rear p591-p593), solid axle when the second number is negative, sideways bend of the tyre (p595). The game also lifts a leaning wheel, in some cars by 9 cm; this is left out because the wheel would hang above the road.

## Damage

**Things that give way cost neither life nor speed** (bollards, bins, lamp posts of 12 m; the user's word, then **measured in the running game on 2026-12-28**, `python rebase/compare/things.py`): of 13 blows at 17-20 m/s that the game's own watch (`PropSystem.AddWatch`) reported as knocked over, 11 left the damage at exactly 0 and 11 took no speed. The others came together with a second blow, probably a wall or a kerb: ours took damage on the same way too. The 0.3 for kinds 4 and 5 in the table at game.7b0+0x82C0 (0x89EA90 gives the kind, 0x886370 multiplies) is therefore not for these things. Not hit yet: shelters, phone boxes, hydrants.
Code: `damage.rs` (force, parts, hinges, falling off), `cars.rs` (`Panel`, `Bend`), `carmodel.rs` (`Model::dent`), `surface.glsl` (`scratch`). R repairs and puts the car on its wheels, T repairs and goes back to the start. What it does to driving: "Boost and state of the car".
Without driving: `ReDSF.exe --shot p.png --car 62 --place 2 --look "2.2,-0.25" --hit "0.3,0.3,2.3,0,0,-1,22" --then 200 --hurt` (place and direction from the car, m/s).

**Read from `Driver.exe`, checked in the running game on 2026-12-28**: into a wall at 60° with the front corner, 11 m/s: the sum is 0.0185 in the game and 0.019 in ours, bonnet, bumper and front structure 0.148 / 0 and 0.15 / 0. Different: the wing and the lamp on the side of the hit (0.148 / 0 in the game, 0.15 / 0.08-0.10 in ours), and in the game the far wing takes as much:
- Hit (0x89E9B0): nothing below 0.5 m/s; x = v · 0.074568 (1 at 30 mph); damage = 0.025 · x · 1.15. **Corrected 2026-12-28**: the game's own script sets the scale to 0.025 (`setOverallDamageScalar`), and x² / 1.9 counts only above x = 1.9 (92 km/h); ours had 0.05 and x² from 1, so the sum grew 2 to 4 times too fast and parts fell off too early. Against a car its share of the speed times 3.5 (front), 4.9 (rear) or 4 (side) instead of 1.15 (0x881620). From below and from the roof a factor down to 0.3 (0x8816A0). The car's sum is in 0x881A00, a wreck at 1.
- Share of parts (0x8858F0): reach = size of the car in the direction of the hit · (sum + 0.01) · p138 · 1.5 (glass · 1.5 more), falls as 1 − (distance / reach)², a part gets it 4 · 0.05 / 0.025 = 8 times. Parts with bit 22 of their flags take blows on the front only, with bit 23 on the rear only, from the side by their place along the car; the front structure (role 37) at most p504. Each part has two numbers, right and left (0x89DCF0).
- Glass: 3 states of cracks at 0.15 / 0.3 / 0.6 of both sides together (0x89B070), one above the other in the texture, 0.25 each.
- States of parts (0x89DE20): 2 loose, 3 hanging, 4 fallen off. Bumpers and boot from the car's sum 0 / 0.4 / 0.75, bonnet 0.1 / 0.75 / 0.97; one hit raises the state by 1 (above 0.25) or 2 (above 0.6). Doors and wings only bend and fall off at 0.97.
- The dented shape, hinges and bodies of parts are in the cars' files (`../rebase/lib/driversf-forza/research/damage.md`, `upvh.md`).

**Mine:** movement of loose parts, flight and rest of fallen ones (they do not hit the car or walls), mirrors and spoilers falling off, strength of scratches and colour of bare metal, one hit from several touching points at once.
**In the game, not in ours yet** (2026-12-28, read in `Driver.exe`; hinges and the meaning of the numbers found by driversf-forza, MIT, `damage.md` and `handling.md`):
- 0x3444 (p501) multiplies every blow that the car takes; no car changes it from 1. 0x344C (p503, 0.9 in 145 of 150 cars): from this sum on the engine burns, from 0 to 1 at a wreck (+0x11EC).
- 0x3450 (p504, 1 in 40 cars, 0.5 in 26, others between): the most that the front structure (role 37) gets. In ours since 2026-12-28, with the two bits (0x8858F0).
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

- Scraping (0x8809F0): tangential speed² · 0.002 · (damage + 0.1) goes to a second pair of numbers of each part within 0.35 m (+0x10, +0x14), so it scratches and does not dent. Blows of one thing within 0.25 s add up to a limit (0x881810), which is 1 for the usual car.
- **A hanging lid falls off** (0x8716E0) when it is pressed to 0.8 of its way for 0.2 s (in ours since 2026-12-28, only lids with the hinge at the rear, as there). A part weighs 20 kg for each m³ of its shapes, at least 5 kg. A hanging mirror is a pendulum in a box (p571-p582).
**The wheel after a hard front hit** follows its arch (`arch` in `carmodel.rs`), only in the picture. Open: does the game move the wheel, and does it dent so much? At a sum of 0.51 the whole left front already has 1.00 here. That was measured before the scale was corrected (2026-12-28): look again. To see ours:
`ReDSF.exe --size 1600x900 --car 62 --place 2 --look "-1.57,-0.05" --hit "0.6,0.3,2.3,0,0,-1,40" --then 200 --hurt --shot p.png`
**Missing:** dents from the game's sheet as normals (RGB of `00122b6db3fa1227`, flat = 126, 87, 255), dirt, a test in `check`.
**Not checked:** crashes in real driving, parts lying on the road, other cars, frame time at the moment of a hit.

**Bent metal and dirt from the game** (2026-12-28, not judged): the sheet `00122b6db3fa1227` holds the directions of dents for every kind of panel, its alpha the scratches. `dents()` in `car.frag` bends the light by it, as strong as the panel is hurt (times 1.6 at most to the full sheet: ours), in every style. A whole car does not change. The sheet `001251560b05e528`, laid out the same way, says where dirt gathers; so far only Modern has dirt. Seen on two pictures (`--hit`), not beside the real game.

## Boost and state of the car (2026-12-27, not judged yet)

Code: `boost.rs` (the bar), `vehicle.rs` (`blast`), `hud.rs` (`bars`), `Smoke::fumes`. Key: Shift, a new press for every start.

- **From the game's scripts** (confirmed on the files): bar 100, start from 10, 60 points a second, so 1.65 s; back at 7 a second below 15 points, 9 above, 11 at 100: full again in 11.6 s. It ends in the air after 5 m. The game sells two upgrades of three levels: the size (120, 140, 160 points, used up at 38, 32, 28 a second, so 3.2, 4.4 and 5.7 s) and the filling (1.2, 1.4, 1.6 times faster). Until they can be bought, one level for both is chosen in the menu, "View and instruments", "Upgrade of the bar"; kept in `boost.txt`. Films and pictures use the bar without upgrades.
- **From `Driver.exe`** (0x8BBE30, 0x8BEE70, 0x8BD170; not checked in the running game): engine torque x (1 + 1.5 p), grip x (1 + 0.2 p); p shoots up to 1.5 in two beats, holds at 1, falls in two. `topSpeedIncrement` (2.5) is multiplied in, but no reader was found; the speed limiter stays as it is.
- Challenger from 72 km/h after 1.65 s: 98, with the boost 115 (test `faster`).
- **State of the car**: the yellow bar is 1 - `Damage::total`. Above 0.9 the engine has 0.8 of its torque (the game's). At 1 the car is a wreck.
- **Mine:** a wreck does not pull at all, smoke from 0.75, the hiss of the boost.
- **Camera** (2026-12-28, not judged; 0x5D0970, measured in the running game): the pressure times how fast the car is of its best: up to 2 m further back while it holds, up to 20 degrees wider, trembling; it comes slowly (1 % a step of 1/120 s). At 25 m/s after 1.5 s: 0.6 m and about 6 degrees. Ours went back twice as far until then. Bonnet and bumper do not change. `Kick` in `camera.rs`.
- **No flames in the game:** the program knows the name `EParticleEvent_nitro`, but no file has such an effect. The boost is seen on the bar and by the camera only. R repairs and fills the bar.
- **Compared with the running game** (2026-12-28, `python pair.py`'s drives `boost` and `ram`, Challenger): after 1.5 s of boost at most 1 km/h apart, 0.5 m after 5.3 s. Until then ours pulled 5 km/h too hard and spun its wheels: the game multiplies the losses of the engine and the shaft by the same factor as the torque (0x8C3CF0).
- **The exhaust** (2026-12-28, not judged; `Smoke::exhaust`): from every pipe of every car that has the marker 77 (137 of 150), the player's and the traffic's; all of it to 18 km/h, none from 36 km/h on, seen up to 40 m. Numbers and picture from the game's own effects `exhaust_smoke` and `exhaust_smoke_2`. Left out: how the revs change it (0x881DD0 has something there), a pipe that has fallen off. Beside the game at the same place: `compare/out/exhaust.jpg`.
- **Missing:** buying the upgrades, the boost and the ram in films.
- For pictures: `--boost`, `--fuel 40`, `--worn 0.85`.

### The ram (2026-12-27, not judged yet)

Code: `Ram` in `boost.rs`. Key: Left Alt, hold and let go. Numbers from the script `ramability.lua` (confirmed on files); the mechanics from `Driver.exe` (0x7AB5B0, 0x7AAE50, class table 0xE2D920), its speeds and its camera measured in the running game on 2026-12-28.
- **Holding:** 20 points at once, then 8 a second; full after 1.5 s; needs 5 m/s. While it charges the car gains up to 4.3 m/s. An empty bar lets go by itself; 5 m in the air, the sea or a wreck cancel it.
- **Letting go:** up to 17.3 m/s more at once, for up to 0.4 s; turning and sliding sideways die out by a tenth each 1/120 s. The script says 30 (`extraSpeed`), the car gets 0.577 of it, whatever its mass and the charge; why was not found. Then the "parachute" (up to 1 s) brakes it, down to 10 m/s, and lets it come back to the speed it had **when the charge began** (or before the throw, if that was lower).
- Challenger at full throttle, charged from 14.2 m/s, the game and ours: 25.3 and 25.3 m/s before the throw, 41.8 and 43.0 after it, 10.5 and 10.3 after the braking. The strong braking after a miss is the game's.
- A hit car is damaged 1.2 times harder (`targetDamageScale`). The ramming car takes no damage during the throw: a guess from `damageScale`, which the scripts leave at 0.
- **Camera** (2026-12-28, not judged; 0x5D0FA0, measured in the running game): while it charges the eye moves evenly up to 4 m **ahead**, in 1.5 s, at the same height and **looking the same way**; at full charge it is 1.1 m behind the middle of the car, trembling by 2 cm. Let go, it flies to 0.5 m behind its place in 0.2 s and comes home in 0.5 s. Until then ours also turned to keep the car in the middle, which was much too strong. Bonnet and bumper keep their angle; the charge shakes them by up to 0.5 cm and 10 cm.
- **Compared with the running game** (2026-12-28, drive `ram`): 1 km/h apart to the end of the throw. The braking after a miss begins together, but takes 0.2 s in the game and 0.12 s in ours: the game counts 15 of its own steps, which do not come evenly there.
- The bar burns while it charges and goes out when the key is let go (0x7AB570).
- **Mine:** the hiss. **Left out:** 1.2 times the tyres' grip while braking (guess), the ban on starting in a drift, the cancel at 1.5 m of height.
- For pictures: `--charge 88` (held for so many `--frames`), `--ready` (held in `--steps`). `--place 5 --traffic 40 --other 5,2.4,-7 --ram 21 --gas 1 --charge 88 --frames 108` shows a hit.
- Seen on the way, not repaired: smoke of the tyres ends in a straight line where its pictures cut the road.

## Traffic and people (2026-12-27, not judged by the user yet)

`roads.rs` (the game's road graph), `traffic.rs` (cars), `pilot.rs` (the program's own driver for films, `film.md`), `people.rs` (people), drawn by `CarPainter::others`. How many: menu, "Weather and traffic" (cars in parts of the game's own number, 90 within 250 m = `FULL`; people up to 60); kept in `sound.txt`.
- **From the game:** roads, lanes, pavements, which roads meet; the 14 models of its set "Free Drive"; 73 people with faces, clothes, colours and skeletons.
- **The game's own animations** (2026-12-28, `moves.rs`, not judged): three walks for men and three for women, the sprint when they run aside, the pause when they stand. The step follows the speed, so a foot on the ground slides 15 cm at most in a round of two steps (test `roads`). The jumps aside are used since later that day (below); turning round, frights at a horn and the feet on slopes (0x57F5B0) are readable, but not used yet. Drivers still sit as `sit` in `people.rs` puts them.
- **Ours:** how the cars drive (the "intelligent driver" model, crossings are reserved, two green phases of 10 s), blows between cars. How the game's program decides to brake was not found: the parameters for Lua are empty.
- **Speed on each road** (2026-12-28, not judged): the game's own table (`FORMATS.md`), 6-26 m/s; until then a guess from the name of the road.
- **How the game's drivers think** (read by Astra 6.3 in the program, the whole report: `astra-2026-12-28.md` beside the database of `code/`; only the main numbers checked by us, not written into the engine): behind another car up to its speed + 5 m/s per second of gap, at a red light half the distance as speed, braking up to 15 m/s², a new plan 16 times a second near the player.
- **The player** (measured in the running game and written on 2026-12-28, not judged). Standing in a lane: the game's cars slow down to 20-25 km/h from about 35 m and go round. Ours also look where the player will be in the next 2.5 s: one who cuts in, crosses or comes the wrong way is braked for, with the horn.
- **After a hit** the game's cars never stop for good: pushed from 70 to 90 km/h they are at 40 a second later, back on their lane, and drive on. Ours the same (`push`, `slide`, `back`): a light touch leaves a car on its lane. Test `roads`: of 108 cars hit at 2-8 m/s 7 are off the road after 2 s, 2 after 15 s; 36 cut-ins, nobody runs into the player.
- Nobody can be run over, as in the game: people jump aside.
- **Walls** (2026-12-28; not measured in the running game yet): nobody goes through a wall, a house or over an edge (`touch`, `free`, `glide` in `people.rs`). Whoever has a wall behind him jumps to the other side while there is time, otherwise he runs along the wall. To another pavement he goes only where the line is free. Before: 31 497 of 1 014 408 moments inside something, now 0 (`check roads`).
- **Jumping aside** is one of the game's eight animations for it (`Avoid_N` to `Avoid_NW`), the one that fits the way out, with its own way over the ground; it goes up to 1.9 times as fast when the car is near. Afterwards six of ten scold the driver (`post_avoid_react`; how many is ours).
- **They shout** when they have to flee from the player: the event of each person (`FORMATS.md`), at most three at once, the nearest ones. What in the program starts a shout was not found, so the moment is ours, after the memory of the author of pull request 3.
- **Cost** at 2560x1440, Max, 36 cars and 36 people: 11.15 → 11.58 ms a frame; loading 0.75 s longer.
- **How many cars in one picture:** every car has its own materials in the frame's list, 64 numbers each (`dress` in `carmodel.rs`), with its paint, its lights and the light map it stands in; `Piece.car` is 1 + its first material. People are material kind 4: two bones move a point (`car.vert`), the rays see stiff pieces.
- **Changing lanes and overtaking** (`think` in `traffic.rs`): only into lanes of the same direction, after 0.8 s of the indicator; also around something that stands in the way. On roads with one lane a way (13 of 408 km) nobody overtakes.
- **Dents** (`crumple` in `main.rs`, `Model::twin`): the rules of the player's car. Takes keep them (`DSFT2`; `DSFT1` is still read).
- **Indicators** on the game's own lamps; the brightness is mine. Traffic lights show the right lamp in every style.
- **Ramp truck** (model 298, `Deck` in `traffic.rs`): one drives up its back and jumps off, also while it moves. The shape of the deck was read from its mesh. The other trucks are only obstacles.
- To see it: `ReDSF.exe --shot p.png --bare --traffic 40 --place 5 --frames 60 --other 3,1.6,-4.2 --ram 35` (camera left, up, ahead of the nearest other car; the player drives into it at 35 m/s); `--truck` picks a ramp truck, `--gas 1`, `--dents 27`, `--blink -1`.
- **How the game does it, for traffic 1:1** (2026-12-28; found by driversf-forza, MIT, the radius, the limit and the carriers read in `Driver.exe` too, the counts are its measurements): every road that comes within **350 m** of the player is switched on whole and its cars appear along its full length, so new cars show up 318-666 m away and vanish at 311-656 m. About **86 cars within 250 m** (77-98 in most looks), 500 at most. Cars hang on carriers that go round each lane by a clock, so the same time gives the same traffic. Ours since 2026-12-28: 90 within 250 m at most, in all twice as many up to 350 m, in view they appear only beyond 300 m, gone at 400 m. The model comes from the game's weights for each road (`odds` in `roads.rs`): two tables, for 1214 and 19 roads; a ramp truck is one car in a hundred.
  **Rare cars**: beside the 14-18 models of the chapter the game keeps up to 10 more (at most 3 cars of each, made 128-256 m away). Their models come from the list of the first of 17 circles on the map that holds the player (`interestingVehicles` in each chapter's `traffic/trafficspoolingdata.lua`): number in the list = N * (1 - cos(r * 90°)), so the first half gets two thirds of the draws; a new model at most once a minute. The draw was read in `Driver.exe` (0x7EB970).
  Where: `traffic` in `../code/names.txt`; the documents of driversf-forza `draw-distance.md` (1), `traffic.md` (which cars, "interesting" cars) and `runtime-traffic-pools.md`: `python ../code/others.py read driversf-forza traffic.md`.
- Police: next chapter. The longest wait at a crossing in `check roads` is 47 s with 78 cars and 61 s with 169 (the lights take 26 s in turns, a queue needs two greens). A step of the traffic takes 0.26-0.62 ms with 78 cars and 0.5-1.25 ms with 169; a frame of Modern High at 2560x1440 7.7 ms with little traffic, 8.9 ms with all of it.
- Tests: `check roads [map.png]`. Pictures: `--traffic 36 --people 36`, one person from near: `--portrait 0`, the player's driver: `--portrait driver` or `side`.

## Police (written 2026-12-28, not judged by the user yet)

`police.rs`: the rules, the way through the streets, the wheel. `patrol.rs`: what it does to the traffic, the player, the lamps and the sirens. Switch: "Police" on the page Weather and traffic.

- At most two patrol cars in the traffic. A hit on one begins a chase when it is hard enough (2500 from the front, 5000 from the side, 20000 always: the game's numbers; in which unit the game counts is a guess, ours is N·s). Up to three cars; a new one comes after 5-10 s from at least 100 m away.
- Ends: 100 m away from all for 10 s, or slower than 10 m/s with one within 25 m for 10 s. Both are the game's. Caught costs nothing yet. Going into another car with Shift ends it too.
- Ways (the shortest over the roads), steering, ramming and what a stuck car does are ours.
- **Tested:** `check police` (in `test.py`): 42 of 48 chases reach the player, half of them within 13 s. The test wants 80 %. The sirens and the other new sounds really play and end (`sound::street::single_ones`), but nobody has listened to them. **Missing:** barricades, helicopter, voices, felony that grows, police that sees speeding.

### How the game does it

Read in the game's scripts `gamelogic/felony/*.lua` and, since 2026-12-29, in `Driver.exe` (names `getaway`, `chase`, `patrols`, `skill` in `../rebase/code/names.txt`; where to look came from xob0t's [DriverSFDecomp](https://github.com/xob0t/DriverSFDecomp), every rule here was read again in our own database; not measured in the running game).
- **Only a hit on a patrol car starts a chase**, never speed: force 2500 with the player's front, 5000 with the side, and the player must have been the faster one; 20000 always. A weaker hit from 5000 on makes it sound the siren once; a second one while it warns starts the chase.
- **Who chases:** 3 cars, up to 5 (chapter 0 and 2: 2 to 3). Models 265, 269, 271, 280, 302; each has a list of the player's cars that it fits.
- **New ones** come only while fewer than 3 are left and only in the first 120 s. The wait of 5-10 s runs faster the more are missing: two missing, twice as fast. First a patrol car that is close by joins (within 20 m less than `patrollerRadius`, so 380 m, in the story's chapters mostly 230 m; by road within twice that); only when there is none is a new one made, at least 100 m away, from behind, from the front or half as often from the side, at 15 m/s. While the countdown of the escape runs it always comes from behind (DriverSFDecomp says from the front; the weights, the sums and the sorting in the program say behind). The rule with half of the damage means **the first police car, at the start of the chase**, not the player's car.
- **One is lost** when it is wrecked or further than `patrollerRadius` (400 m, in the chapters mostly 250 m) for 3 s.
- **Escaped:** nobody within 100 m for 10 s, and that only begins to count 10 s after the start. **Caught:** slower than 10 m/s with one within 25 m for 3 s, then the countdown of 10 s that the player sees, so 13 s; a moment faster or alone and both begin anew.
- **The circle of 500 m** (warning at 350 m) is about the player who has left the hunted car with Shift: further from it than that, or up in Shift from level 4 on, 10 s run (caught and escaped wait meanwhile), then the chase is over.
- **Tactics**, only with more than 3 cars and three at least: every 3-8 s (faster with more cars) one of them gets a task for 15 s: the nearest rams, the furthest falls back, or one has an accident (drawn with the weights 1, 1 and 0.2).
- **Patrol cars:** 5 at most, at least 250 m from each other; during a chase in which the player is the police there are none.
- **How well the player drives** is a number from 0 to 1, reckoned 120 times a second, standing still in Shift. It grows with sliding and jumping (0.0025 a metre), a trailer (0.05), speed (0.00048 a step times the share of the car's top speed), 5 s above 26.8 m/s without a hit and alleys at that speed (0.00016 a step each); hits take 2.5e-6 of the blow; it sinks by itself. Each has the script's weight (`playerAnalysis`). The police drive by its **cube**: at 0.5 they are only an eighth of the way from their easy numbers to their hard ones.
- They attack in groups: a try every 30 s, 2 from behind, 5 from the front. The way the player drives (slides, jumps, the wrong lane, hits) decides how fast they are.
- **Player as the police** (`felonychasedata.lua`): 1-2 cars, the other one drives 35-40 m/s and waits for the player (20-49 m/s), a hit counts 1 to 1.6 times but at most 0.3-0.5 of its state.
- To look further: `python ../code/others.py read felony-rework` (a big mod by other people: patrols, roadblocks, helpers).

## Shift (written 2026-12-28, not judged by the user yet)

Up from the car, over the city, down into another car or back into the own one. `shift.rs`: heights, the camera, which car is meant, hands for the car nobody drives. `above.rs`: what it does to the cars, the streets, the time and the picture. The camera, the choice of a car, the overlay and the signs are the game's (below); the way up and down and the light on the car are ours.

- **Its sounds** (2026-12-28, not judged; `Sound::aloft`): going up, to the top, down, the hum above and the wind of flying are the game's events with its own parameters for height and speed (`../code/names.txt`, `zapSound`); test `aloft`.
- **Keys** (the game's: `CONTROLS.md`): Left Shift or a click goes up; again, and let go, into the car that is meant. W S A D or the mouse fly, a flight to the side turns the camera too, arrows left and right turn it round the middle, up and down or the wheel height, Z back to the own one. Also in the menu.
- **The camera after `Driver.exe`** (2026-12-28, not judged; heights, distances and angles measured in the running game, the movement only read in the code; addresses: `../code/names.txt`): a flight to the side turns it by up to 99 degrees a second round the place in the middle and, at the street, leans it by up to 11 degrees; eye and middle come after the movement (6 and 13 parts a second), so it swings into a turn. After going up it follows the car that was left until the player moves.
  Which car: the one in the very middle, else the nearest to the middle (9.6 m at the street, 35 m higher up), and it stays until 19.2 or 50 m. **The game does not pull the camera to a car**, it only chooses by itself.
  Ours: a mouse gathers speed faster than the keys; only at the top a flight to the side does not turn it (`RotationSpeed` is 0 there). The heading of the car is kept at every height; north is not ahead.
- **The signs are the game's scenes** (2026-12-28, not judged): the turning ring, the red sign that shrinks into place, the card of the car that slides in, the boost bar (`Hud::live`). ZOOM IN/OUT and Z are still ours. The blue ring around the own car was our invention and is gone (the user: the game has none).
- **Heights, measured in the running game:** the eye stands so high over the place in the middle and so far behind it, and looks right at it. Speeds are the game's, time runs at 0.2.

  | Height | Up, m | Behind, m | Angle of view across (16:9) | A car can be chosen |
  |---|---|---|---|---|
  | 1 | 6 | 25 | 90 | yes |
  | 2, shut in the single game | 75 | 30 | 75 | |
  | 3 | 380 | 100 | 65 | yes |
  | 4 | 2000 | 835 | 75 | no |
  | 5 | 3500 | 3100 | 70 | no |

  Ours: the eye stays 1.8 m from the houses and out of them and glides along walls. The game's rises or comes closer behind an obstacle; how was not looked up.
- **The zoom keys** (`camera_functions.lua`, `buttonlayouts.lua`, the game's own hints): `Zap_Up` goes **nearer**, `Zap_Down` goes **away**. So up and RT are ZOOM IN, down and LT are ZOOM OUT. Ours were the wrong way round until 2026-12-28.
- **The overlay** (`iris.rs`, `iris.frag`; compared with the running game): five of the game's six rings, the sixth one is never lit. They bend the light of the scene before its tone curve, what they add is cut off at 1, and the sparks are read as sRGB. Modern bends the finished picture.
  While a car is meant, a corner at the lower right is taken out of two rings within 0.35 s, so that the car on the card is seen; the sparks go down to 0.9 besides (`HOLE`).
- **The car on the card** (`Game::card` in `above.rs`, `car.vert`): the real model of the car that is meant, before a camera of its own. Its scale is the game's rule, its way in from the right (x 6 to 1.7 in 10.5 frames) the game's scene. **Measured:** its turn, from the matrix in the running game; its place and the angle of the camera, from points on one picture (within 3 of 2560 pixels). **Guess:** the game divides by the width of the collision box, we take the seen width times 1.11, right for the Challenger. Lamps are off, no rays see it. Looked at only with the own car, in Original by day.
- **The top height** has the net of all streets with a red drop (`google_map_show`, `google_map_icon`) instead of the round map. Missing: the fading between the two (`minimap_to_zap_in`, `_out`).
- **Another car:** place, direction, speed (faster, by the game's rule), paint and dents stay, our driving takes over with the car's own numbers. The own car joins the traffic, turns back into a lane and drives on; while the player is above, it is driven too. A wreck throws the player up after 2.2 s; 1 s without damage after coming back.
- From higher up the streets are filled where the player comes down, and no car appears where he looks.
- **Tested:** `check shift` (in `test.py`): 798 flights without a moment in a house, closer than 0.9 m to one in 6 % of the pictures, straight on and in bends, never shown from inside of one; the car that was left 63 times 25 s, 95 % within 0.74 m of the middle of its lane; 24 of 24 cars change hands. Pictures: `--shift level,seconds ahead,right,down,1,0.6` (the fifth number takes the nearest car over, the sixth flies to the right at the end): Original and Modern, High and Potato, night and rain, Vulkan errors 0. Nobody has flown it in the window yet.
- The game's mood for every height in Original and Console (`Screen::aloft`; Modern keeps its own light), and three of its sounds (up, down, not possible), not heard yet: 2026-12-28.
- **Missing:** the trail of light on the own car; locked cars (there are no missions); height 75 m, as in the single game.
- Seen, not repaired: on one very steep street (sutro_8l_north_01) the car that was left rolled back (it now brakes harder the steeper it stands, not tried on that street again); from 6 km the sea in Original is made of squares of different brightness.
- **The white plate from 6 km** (repaired 2026-12-28) was a hole in the sea. Eight plain shapes of the city's file lie where the file has no cell of its own, and were lost with it; now each gets a cell without details (`Cell::lone` in `map.rs`). The bright shards between the houses were gaps in the plain shapes with the sky behind them: looking down, the background now has the colour of the ground (`light.comp`).
- **After the user's pictures of the game** (2026-12-28, not judged): an orange ring in the middle, a red sign when nothing can be taken, a card with badge, model, speed, strength and drift (`vehicleStats`), the keys for the height beside the map, garages over the city, Z on the own car. The burning edges we made after them are gone: they are the overlay. The dark star behind the ring on those pictures is a fault of the user's game (the user): left out.
- **The light on the meant car** was too strong (the user) and is now weak: a light white tint and a small warm spot, as `zapraysconfig.lua` says (scale 0.5).
- The green pulse on `shift-farest.png` is a ring of the overlay that swells once while the height changes, not a place in the city. Our copy of it over the park is gone.
- `--shift` in a picture needs `--traffic` too: only then are the roads read.

### How the game does it

Read in the game's scripts, there called "zap": `gamelogic/zap/system/zapcore.lua`, `zapmodes.lua`, `settings/zapsettings.lua`, `player/localplayer/localplayer.lua`. The program flies the camera: `shift` in `../code/names.txt`, read on 2026-12-28.

The metres are those of the scripts; the running game stands at 6, 75, 380, 2000 and 3500 (above).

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

- **Which:** models made only of the materials `prop_*` or of traffic lights, up to 7 m wide and 15 m tall, standing on the ground: bollards, bins, benches, lamp posts, signs, phone boxes, bus shelters, traffic lights. The game has a list of its own in `Driver.exe`; 129 of the 130 models compared stand in it (`FORMATS.md`, "Props").
- **They go to pieces** (2026-12-28, not judged; `Bit`, `breaking` and `wreck` in `map.rs`, `shatter` in `props.rs`, `Wreck` and `strew` in `city.rs`): the game's own list has 335 pieces with their places (`FORMATS.md`, "Props"), so shelters, booths, masts, benches and hydrants come apart as they do there, and a stump stays in the ground. The masts with an arm over the street fall too, although they are wider than 7 m. How the pieces fly is ours: with the blow, away from it and up, the near ones fastest.
  The picture of the pieces is made when a thing breaks (0.05-0.25 ms on an M1); 48 broken things keep theirs, then the oldest are cleared away. Takes and films show them. Sound: the material of each piece, four falls in a step at most.
- **What they throw** (2026-12-29, read from the file and the program, not measured in the running game; first by naymapl, pull request 4): splinters, papers, rubbish, sparks and dust come from the game's own list, for each model and for a light, a middling and a hard blow (`FORMATS.md`, "What a thing throws", "How a bit flies"). Our own sparks and dust are gone from things on the street. A light blow throws nothing from most of them. The water of a hydrant stays `Smoke::jet`.
- **Ours, not the game's:** the masses that they fly with (from the size, 10-250 kg; the game's own weights only say how hard a blow is), how they fly (what a hit costs is measured: nothing, see "Damage"; the 3-6 km/h that stood here had no source). Below 1.5 m/s a thing stops the car.
- They lie where they fell until the game would forget their square (2026-12-28, the author of pull request 3: "after driving far enough away everything came back"; not judged). The game holds the 18 nearest squares of 512 m; when a nearer one needs room, the farthest drops out, and what is broken is remembered only as long as the square (`City::hold`, `Props::stand`; `FORMATS.md`, "Props"). That is 0.8 to 1 km from the edge of the square, in the tries 1.0 to 1.4 km from the thing. To see it: `--prop 20 --frames 200 --away 1500` drives there and back before the picture. Ours: a new square is there at once, the game reads one after another. A street lamp goes out. Cars of the traffic knock them over only when they slide after a hit.
- They are drawn by writing their points anew, so the picture, the shadows and the rays need nothing special.
- **Sound:** the game's own, one for each of 26 materials when a car hits a thing and another when it falls (`map.rs`, `prop_kinds`; test `heard`). Things of metal with wood and of plastic with fabric were silent in the test when they fell.
- **Hydrants** (two models, 798 in the city, recognised by eye): water shoots up about seven metres until its square is forgotten (`Smoke::jet`). Look and sound of the water are ours. It does not push cars and leaves no puddle.
- To see it: `ReDSF.exe --shot p.png --bare --place 1 --prop 25 --nth 6 --frames 55` (drives into the seventh nearest thing at 25 m/s; `--tall 8`: only so tall ones; `--bits 6`: only what breaks into so many pieces; `--hydrant`: only hydrants; `--event 23251D42`: only what throws this). `--jet 3,9`: water beside the car.

**Indicators of the player's car:** in the menu under Cars, left, right or both; they go out after the turn. Green arrows beside the speed are ours, because old American cars hardly show them from behind. They tick; that sound is ours, none was found in the game's banks.

**2026-12-28, not judged:** a hydrant's water lifts a car that stands on it (11 500 N, ours); what lies on the ground is written into takes and shown in films (older takes simply have nothing there). **Missing:** a puddle round the hydrant, sounds of some materials; things still fly with masses that are guesses (`Spot::mass` in `map.rs`; the game's are in `Spot::weight`).

## Tokens, garages, money, the map (written 2026-12-28, not judged by the user yet)

`progress.rs`: what the player has, in `progress.txt` beside the program. `goals.rs`: what happens near a token or a garage. `hud.rs`: signs and the map.

- **Film tokens** ("znaczki" in the user's list: the blue ones): the game's 130 at the game's places, taken within 3.5 m, 2000 each. On the round map only those within 250 m.
  **Signs and panel** (2026-12-29, from the files and the program, not measured in the running game; first by naymapl, pull request 4): the game's own two signs (`FORMATS.md`). Over the street at 0.7 of the model's size, 1.5 m above the place, up to 300 m away (0x845C50). On the map 15 m to each side.
  A taken token shows the game's own panel with its bar: "Movie challenge unlock", "Progress..." and how many of the next ten (texts 246418 and 245966, 0x6D1E60). The tenth shows the title of the film challenge that it opens and "Unlocked!" (245785). The line TOKEN + 2000 stands in the corner for 2.5 s. After 130 tokens there is nothing more to open.
  Ours: the sign fades over the last 25 m, and the panel leaves out the picture beside the title. The game's sign has a dark back 8 cm behind it; ours paints both into one picture.
  To see it: `--token 3` (the third token), `--token 9,100` (its sign 100 m ahead).
- **Garages:** the game's ten with its prices; bought by driving there. Each brings more cars to buy (the game's list and prices), repairs the car and pays 100 a minute. All cars stay free under Cars.
- **Money for driving well** (2026-12-28, not judged; `stunts.rs`, `Menu::feats`; `--feats` shows the lines): read from `Driver.exe` (addresses in `../code/names.txt`), not measured in the running game. Nothing is paid for what is knocked over: only a mission does that (the author of pull request 3, 2026-12-28).
  | What | When | Pays |
  |---|---|---|
  | drift | the car points more than 10 degrees beside its way at over 13 m/s; ends below 7 degrees or 8.9 m/s | 1 a metre, and 100, 150, 250, 500 more from 100, 150, 200, 250 m on |
  | jump | no wheel on the ground, in a straight line | the same |
  | overtaking / near miss (oncoming) | within 5 m to the side, 20 mph faster / always | 5 / 10 each, paid 3 s after the last one |
  | boost | after 1.5 s of it | 1 a metre |
  | reverse turn, 180, 360 | | 50, 50, 100 |
  | barrel roll, over another car | | 500, 100 |
  A hard blow stops it for a second (from 7500 on in its scripts; that this is N·s is a guess). Ours: how a sliding rear wheel is told (slip over 0.2), and that a drift broken by a blow is still paid. Words and sounds are the game's. Missing: driving under a trailer.
- **The map** (2026-12-28, compared with the running game at one place, not judged; `Dial` and `Streets` in `hud.rs`, `streets` in `map.rs`): the streets are the game's own model of them (`FORMATS.md`, "Streets of the minimap"): white streets, black edges, grey alleys, brown tracks. Until then they came from the collisions, with small ways that the game does not show.
  Small: a camera 350 m over the car sees 110 degrees across 270 units of the 1280 screen, 3.7 m a unit. **Unfolding** (Tab, held): the picture grows by the scene `expand_map` in 15 frames, 0.25 s; the angle is 73 degrees at once, height and lean go evenly to 1700 m and 8.183 degrees; letting go is the same backwards with 110 degrees at once.
  Still different: the signs of activities, challenges and dares; which garage is shown at the rim; the fading in when it appears (`minimap_show`, 20 frames). The flashes of the frame (`minimap_flash_*`) are not missing: the game's scripts set `iMinimap_flash` only in one mission and at the start of one chapter, never in free driving or an ordinary chase.
- **The game's own instruments** (2026-12-28, not judged): speed, badges, state of the car and boost are played from the game's files (`scenes.rs`, started in `Hud::live`; `FORMATS.md`, "Interface"), 0.01 ms. HINT too: it slides in (`focus_highlight_entrance`), unfolds to title and text (`focus_expand`, 17 frames), more than two lines come one after another; that it folds up the same way back is a guess. Its key and the keys in Shift are drawn by us (`Hud::keys`, `Menu::button`), because the font has no keys of a keyboard. If the package cannot be read, ours come back.
- **The instruments after the game** (2026-12-28, from the user's 54 pictures in `D:\Windows\Pictures\Screenshots\driver-reference`, sizes measured on them): patrol cars are blue dots, those of a chase white with red around; LOSE THE COPS and LEAVING THE CHASE IN n under the map; the money for 4 s after it changed (not after the garages' rent); the hint in the place of HINT and the bar; the song as two lines with its three keys above HINT; the bar orange with a spark and a ring while boost or ram work.
- **Hints** (the key above Tab): one at a time, about what can be done now. The texts are ours.
- **What the garages pay in the game** (read 2026-12-29 by GPT after xob0t's notes, the main steps read again by Claude: 0x7F6C40, 0x7F6BB0, 0x7F6B00, `garages/data/data.lua`; not measured, ours pays only the first part): every 20 s 100 a minute for each garage, and for the cars owned 150 a minute for each full tenth of all cars, 75 below the first tenth. The upgrade for income makes it 1.5, 3 or 10 times as much; for the part of the cars this is certain, for the garages the number could not be read clearly. Nothing is paid during tasks, chases and cutscenes (it looks again every 2 s), and nothing after 45 minutes without any change of the car's state.
- **Other upgrades** (the same day; `abilityprices.lua`, `collectableability.lua`): 13 steps for 1,435,000 together; tokens are shown within 250 m, 500 m, then everywhere; one adds the film camera.
- **Pictures:** `--unfold [0-1]` (how far; needs `--traffic`, which reads the roads), `--hint n`, `--purse`, `--song n`, `--police`, `--chase n`, `--menu garages|shop|mods`.
- **Missing:** the game's own films behind the tokens, challenges, garages' upgrades, money from driving well.

## Sound and music (2026-12-27, not heard by the user yet)

The game's own sounds, played by its own rules: `wwise.rs` reads the banks and plays them, `vorbis.rs` unpacks the longer ones, `sound.rs` tells them what the cars do. Formats and where each number comes from: `FORMATS.md`, "Sounds".
- **Works in tests:** engine and exhaust of 150 cars (19 of them made of grains), rolling, skidding, knocks of the springs, wind, hits, scraping, pops after letting the gas go, the city around, the menu. `check sounds file.wav [car] [city]` drives through ten situations without a sound card and writes a recording.
- **Cars made of grains** (19: all RUF, Beetle, Camper, Baja Buggy, Miura, MP4-12C, Pacer, Solstice, Desanne and others) had no engine to be heard until 2026-12-28: the game makes the grains 8 times louder (18 dB) before its rules quieten them, and that was missing. The author of pull request 3 had noticed it. `check sounds` watches one of them now. **Missing:** the loops for idle that stand before the grains in `GRBK`; the slowest grain is played slower instead.
- **Mine, not the game's:** the noise of the wind (the game has a model of air), how hard a hit or a scrape is, which of the four kinds of the general ambience plays where in the city.
- **Horns** (2026-12-28; rules read, not measured in the running game yet; `Why` in `sound.rs`): the reasons, how often and how long are the game's. Hit by the player at more than 5 m/s: 80 %; passed by one who keeps to his side of the road: 6 %; by one on the wrong side: 80 %; 0.3 to 0.8 s. A driver who has been waiting behind the player always does it: ours. Before, every horn was silent: `ready` threw away 36 recordings of the shared bank that only the banks of the cars ask for.
- **A car that is passed** has a sound of its own, the air between the two (event +0x44 of its table), louder with the speed at which they pass. How loud next to the recordings is ours. The pitch of what comes closer rises (it was the wrong way round), and the speed of passing had been the distance.
- **The parts of the city** sound as the game's own list says (`Quarter` in `sound.rs`); the general ambience still has guessed kinds.
- Tests: `street_life` in `sound.rs`, `what_comes_closer_sounds_higher` in `wwise.rs`.
- **Missing:** reverb, tunnels, sounds of missions, the horns of passing in films.
- **Music:** 76 songs of free driving in the game's order, with the artist and the title from the recordings. Menu, "Sound and music"; keys M (on, off), comma and full stop (before, next). Two lines show the song for 5 s. Loudness of both is in `sound.txt` next to the program; does it play, which song and is the order random in `music.txt` (2026-12-28), so it goes on after the next start, with that song from its beginning. No cover pictures of the songs were found in the interface packages (`media/GUI_*.fchunk`, `billboards.sp`, `Fonts`, `NonCityGadgets`: 168 pictures looked at). The signs of the keys are drawn by us.
- **The first screen** plays the song of the game's main menu (the user's wish, 2026-12-28), over and over, until driving begins or a song is chosen; it uses the loudness of the music, and the songs of driving wait for it. The game has two and takes the darker one from the second chapter on; ours is always that one, as in a recording of the author of pull request 3. It is unpacked whole (6 minutes, about 65 MB, a second on a thread of its own) and thrown away after it has faded out.
- **From one car to another in the menu:** the shuffle of the game's garage (`HUD_CursorAdd_Shuffle_OneShot`) in place of the click. Found by comparing a recording of the garage with all 402 sounds of the bank `HUD` in three bands (0.93 of 1, the next one 0.88); which code starts it was not looked up.
- `DriverSF.exe` (everything in one) has only the sounds of cars; the music alone is 1.2 GB.

## Weather on the car, blizzard, fog (the user's wish, 2026-12-27, not judged yet)

- **Snow and drops on the player's car** (`Game::fall` in `main.rs`, `soil.glsl`): they gather while it stands under the open sky (snowed under, windows too, in about 80 s of snow or 35 s of a blizzard) and the wind takes them off above 18 km/h, with flakes or drops flying behind (`Smoke::shed`). Snow melts and drops dry when the weather ends. Cars of the traffic have a fixed amount. Drops only in Modern. `--lies 1.2` for pictures. Snow is not slippery: the user's decision.
- **Rain and snow are denser and larger** (`rain.rs`, `MANY`).
- **Blizzard**: the fifth weather, storm and snow together (`Style::blizzard`): flakes nearly level, thick air, lightning, a howling wind (ours).
- **Fog**: menu, "Weather and traffic", five steps (`render::FOGS`, `fog=0` to `4`), in every style and weather. It replaces the switch "Haze" and is kept with the other settings.

## Read in the program, not built yet (2026-12-29)

Read by GPT after xob0t's DriverSFDecomp in our own database; marked (2) where Claude read it again. Nothing of it was measured in the running game.

- **Lights** (2): each crossing has a record of 64 bytes with its own times. The lengths of the first three phases are at +0x20, +0x24 and +0x28 (added up by 0x90B650, which tells the phase 0 to 3), the whole round at +0x2C. The times themselves are not read from the files yet.
- **Queues at lights**: two profiles a road, one for each direction (0x77DA40). Phase 0 is the open one, the other three together are closed; the stop is counted back from the end of phase 0 with the speed of the road (0x77BF40, 2). The braking is a smooth wave that is asked in every phase, also in the open one (0x77B3D0): cars come off one after the other and are not let go all at once.
- **Ways of people on foot**: the 48-byte records at +0xF684 are pieces of road and links between them, no list of dangers. 0x578D20 (2) finds the piece somebody walks on; 0x576970 looks at 0.2 and 0.8 of its length, not at seconds.
- **Sound of a place**: the second half of `AMBV` (+0x1000) holds 128 records of 32 bytes: a rectangle on the map, the Wwise environment at +0x10, its rank at +0x18. The highest rank wins, height does not count (0x54CF00, 2). Which one is a tunnel is not known. A script can put its own ambience over that of the place by the hash of its name (0x53BD30, 2).
- **Horn**: starts when the key goes down and stops when it is let go (0x5516A0, 2), with the car's events +0x58 and +0x5C; it is not sent again while it sounds.
- **Blows and health** (2, but not the values of the constants): the strength of a blow is the length of the impulse that the solver found, friction included, divided by a mass (0x89F250, 0x89EA90): against scenery the car's own A, against a car of mass B the smaller of A and min(A, B) + 6931.7. Leaning on a wall gives small impulses each step, so it stays under the limit of 0.5. Above 2000 kg against a lighter car the limits are scaled by B/D (+0x370), not the damage. No waiting time between blows was found; 0.01 is no time.
- **Motors of the pad** (2, 0xCD0B10): both off up to 0.05. Left: 11468.6 x + 5242.8 up to 0.4, above it 75365.25 x - 9830.25, with a jump between them. Right: 57343 y + 8192. Both reach 65535 at 1.
- **Glass**: entering the third stage of cracks starts one more effect at a marker of the car (0x885050, 0x882DF0; numbers 63 to 68).
- **Sound of the city**: going from one place to another takes 0.05 s, in Shift 1/120 s (0x54D2A0). Shift sets the RTPC `MOOD` (0xBA7B60B8) to 1 and posts 0x697CDF74 (0x54BBB0). A cutscene remembers the three loudnesses at its start and gives them back at its end (0x825320, 0x825A70); nothing was found that silences the city in it, which does not prove that nothing does.
- **Force feedback**: `ForceFeedback.ini` (0x505660) has 28 settings for each of 9 kinds of wheel, in two groups switched apart, 0 to 21 and 22 to 25. How they become a force is not known.
- **Wind**: a car without a sound of its own for it gets a common one (0x5535C0).
