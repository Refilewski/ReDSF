# Physics recorded from the game

A logger records the physics of the running game. The formulas come from `Driver.exe` and are checked against those recordings.
The engine that uses them is `../engine` (`src/vehicle.rs`); its test on recordings is `check game`.

## Tools

| Tool | What it does |
|---|---|
| `..\record.bat` (`record.py`) | the user starts it: copies the saves to `_backup\saves-*`, starts the game and the logger, prints a summary after the game ends. **Not yet tried with the game.** |
| `build.py` | builds `bin/dsf_logger.dll` and `bin/attach.exe` and runs two tests without the game. About 7 us for each step of the player's car |
| MCP `dsf-physics` (`mcp_server.py`) | `sessions`, `summary`, `fields`, `series`, `events`, `params`. Test: `python check_mcp.py` after `build.py`. The same in a console: `python dsflog.py [session [field,field]]` |
| `compare_drive.py` | compares a drive recorded in the engine (key N) with the recordings of the game |

Finding a formula in `Driver.exe`, names of its functions: `code.md`.
In the game's folder the logger changes nothing apart from that copy of the saves.

**Recordings** in `logs/` (only on the disk): `20261225-013610` (98 s, ambulance, id 276), `20261225-014342` (125 s) and `20261225-022952` (over 200 s, Challenger, id 62), `20261225-022737` (14 s, another car).

**Weakest agreement, because there are few recordings:** hits, straightening the car in the air, what happens after a roll.

## How the game drives

Forces are worked out once every 0.04 s, then the speed changes in one jump and the car goes in a straight line until the next beat. Addresses are in `Driver.exe` 1.04 (base 0x400000, no ASLR). `pN` is parameter N of the car.

**Engine and gearbox** (checked on two recordings: engine, shaft and clutch within 0.1 % in 95 % of steps, no wrong gear in 3078 and 2446 steps)
- `0x8C3CF0` engine, clutch and shaft together, `0x8C2F00` gears, `0x8BC3F0` mean speed of the driven wheels, `0x8C0DF0` share of each wheel.
- The clutch grips by 0.1 a step. The gear does not change while the driven wheels slip a lot.
- Rear wheels turn at different speeds (p497: Challenger 1.4, ambulance 1.8).
- Below 2.24 m/s a tyre grips one step after it starts to slip (+0x118). Without this the wheels never break loose and 0-100 takes 7.1 s.

**Ground drag** (2026-12-30, 0x8C0C50 and 0x8BE410): the local player car counts wheels on material 0x38. While moving forward on that material, the factor grows by forward speed x 0.04 x wheel share / 50 per beat, up to 1. Otherwise it falls by 0.04 / 1.5 per beat. Air drag uses (p509 + 0.6 x factor) times the speed limiter and speed squared. The native warmup threshold at 0x1454B60 is zero in the executable image; its runtime value is unconfirmed. The player-only implementation passes synthetic surface and force tests. A live comparison is still needed.

**Brake and handbrake** (`Vehicle.lock`; `0x8BCBB0`, `0x8C0DF0`, `0x8B8110`)
- The brake takes a part of the wheel's speed: f = brake * (1 - p366), rear f * p393 (at most 1); below 0.9 divided by 3.6. Full brake: rear locked, front 0.228 (Challenger) and 0.222 (ambulance). Handbrake: rear only, locked.
- The pseudo-C has a factor of 0.95 next to f, but the recordings do not show it, so it is left out.
- Force = 25 * p368 * share of the axle * mu(slip), along the slip.
- Below p276 * p361 * p360 * idle * 2.5 (Challenger 5.5 m/s) the brake key changes to reverse and the engine does the braking (`0x8BC6E0`, `Vehicle.pedals`). A direction change opens the clutch for one beat before it grips by 0.1 per beat. Releasing reverse selects first gear. The physics log `20261225-022952` records both transitions. On 19 beats around one reversal, `check beat` matches gear and clutch and has a median error in the forward velocity change of 0.0001 m/s. On `plate_straight`, the maximum signed speed difference fell from 7.23 to 4.11 km/h after the clutch change, and to 3.60 km/h after correcting the comparison schedule. The remaining difference is unconfirmed.
- At full brake and below 1 m/s the game holds the car in place (wheel +0x15F).

**Steering `0x8AF860`** (`Vehicle.steering`, within 0.2° in 95 % of steps): +0xBC = angle of the wheels (2048 = 180°), +0xD28 = angle of the front axle's path, +0x133C = slip of the body, +0xDC = steering wheel -1..1 (keyboard: 2.25/s from zero, 4.5/s back).
The wheels follow the path of the front (counter-steer p380) plus what the tyre holds (p379); from a slip of 1/p381 rad the steering wheel works directly.

**Assist `0x8BD9B0`** (`Vehicle.assist`, within 0.002 in all steps): p353 is the threshold of the rear's slip, p354 the slope, p352 the strength, and it works when counter-steering. +0xD64 = lengthwise tyre forces, +0xD68 = the braking part of turned wheels.

**Tyre `0x8B8110`**: one formula for throttle, brake and sideways. The sideways force acts p527/p528 above the road. The load does not change the grip until the wheel is almost in the air: full grip while the spring is pressed, then it fades over 0.3 m above p4. Tyre heat: `0x8B7010`.

**Other forces**
- Rolling resistance `0x8BA760`: -p13 / 4 / number of wheels * wheel speed * min(|speed|, 1), along the wheel. It is part of +0xD68, so it changes the balance.
- Damping of rotation `0x8BE990`: 25 * p14 per second (Challenger 0.125, ambulance and DeLorean 0).
- The spring works along the normal of the road, without the part along the car. Straightening in the air: `0x8BE410`.
- Forces and torques stored in the controls (+0x04, +0x14) times 25 give the change in the car's motion to about 1 %.

**Kerbs**: the face of a kerb has its own type of surface (29), and the wheel stays on the plane it was on.

## Along a wall (2026-12-30)

From two recorded drives of `wall.play` (433 blows; `rebase/code/wall.py`, GPT's analysis; not checked in our engine yet). The law of the blow is the same in ours, so only what goes into it can differ.
- **On recordings:** `contact.change` 0x894600 lifts the point by about 0.306 m to the height of the centre of mass and lays the normal of the wall flat. The points lie at both ends of the car (2.5 m behind, 2.1 m ahead), up to three blows a beat, one after the other, most often rear, front, rear. Their turning is +3.4, -8.5 and +1.9 degrees/s (medians), together about -3.2.
- **Read in the program:** before the blow the game takes min(25 x depth, 1.5) m/s off the speed at the point (0xBF16C0). Ours leaves that out.
- **Refuted:** the height, the limit of the turning or that missing speed alone do not explain "8 in the game, 5 in ours". 8.5 is one blow, the whole beat is less, so perhaps two different things were compared. First measure ours in the same window.

## Measured in the game

Challenger, full throttle, almost straight, corrected for slope, medians in m/s²:

| km/h | 85 | 95 | 115 | 125 | 135 | 155 | 165 | 0-100 |
|---|---|---|---|---|---|---|---|---|
| game | 5.2 | 3.7 | 3.7 | 3.4 | 2.5 | 1.6 | 1.9 | 4.28 s (one start) |

Ambulance, driving in a mission: 55 km/h 3.8 m/s², 75: 2.8, 95: 2.4, 115: 1.8, 135: 1.0, 145: 0.6; top speed 147 km/h; braking 12.5-16 m/s² (often while turning).
Full throttle with full lock from 86 km/h spins the Challenger in 3 s in the game (slip 89°); so does ours.

Open: `test.py` gives 0-100 km/h 4.40 s and braking from 60 mph 20.8 m, while the web version had 4.67 s and 20.6 m. The reason is not known.

## Memory of the game

From the assembly; "confirmed" means seen in recordings.
- Physics step `0x8C0DF0`: thiscall, ecx = car, arguments: specification, controls; `ret 8`. The first 5 bytes (`83 EC 38 53 55`) are whole instructions, so a jump fits. Called by `0x8C4840`.
- Confirmed: 25 steps a second on average, but the position moves with a step of 1/24 or 1/30 s at 60 fps. Speed and rotation do not change inside `0x8C0DF0`: it only works out forces.
- `python rebase/compare/cadence.py` measures displacement projected onto the new velocity in saved 120 Hz traces. All 146 moves on `drive` and 546 on `plate_straight` match 4 or 5 ticks within 0.2 ms. Seven of 177 moves on `boost` fall outside that tolerance. The estimate excludes speeds below 5 m/s and displacements below 5 mm. It does not establish a fixed phase for every run.
- A trial moving the engine car in whole beats improved the saved clock-time drive Z error from 1.38 m to 0.55 m, but failed the fast bollard collision test. The movement change was reverted. A swept translation check now covers stationary props. Traffic and world collisions still need investigation before changing movement cadence.
- Fields of the car, its wheels and the controls: `../code/names.txt` and `FIELDS` in `dsflog.py`; all of them with values from the running game: `live car` (`code.md`).
- Specification: parameter pN is at `0x2960 + 4*N`. Which functions use it: `uses pN`.
- The player's car: `m = *(*0xFE7228 + 0x684)`; when `*(m+0x688) == 0`, the object is `*(m+0x678)`, its matrix is at +0x44. Its link to the physics object (`*(*(object+0x53C)+8)`) is a guess, so the logger can also match by position.

## Camera (`../engine/src/camera.rs`)

Step `0x5B0AD0`, start `0x5B0400`, field of view `0x5AF940`, mounts `0x88DF80`. Own code. The step of 1/120 s follows from constants in the code. Standing still it was compared with a picture of the game (Desanne, id 266): 0-4 px of 720 vertically.
- **Place:** p300-p302 above and behind the car, looking at p303-p305, counted from the middle of the model + (0, p599, p598). Challenger: 5.4-5.7 m behind and about 1.8 m above the road.
- **The driver's eyes and looking back** (read on 2026-12-28 in 0x88DF80, 0x5B77E0, 0x5B8350, 0x5B7EE0, 0x5B6420, 0x5CCEA0, 0x5B51C0; `watch_car`, `Chase::eyes`). In the model, y as in the model (not above the road), ahead counted below 0: eye = (hub of the steering wheel (marker 47) - p430, p431, p432), it looks at (eye + p433, p434, eye + p435). Angle p436 to p540 at p541 mph (bend p561, 0.1 of the way a step), the eye p542 ahead at that speed; both go back to rest when it looks aside (all of the way at p459 = 90°). Sides: left at most p584, right p458; towards the driver's window the eye goes p583 ahead. Back: eye p451-p453, looks at p454-p456, angle p457. Bonnet back: p545-p547, bumper back: the same place at the other end, both + 0.30 m. Ours beside the measured Challenger: 0.366 / 0.363 m left, 1.08 / 1.05 up. Left out: how the head sways (up to 0.1 m) and leans (p438, p443).
- **Field of view**, horizontal at 16:9: p308 = 60° standing, up to p309 = 105° at p311 = 75 m/s (curve p602, p603). At 100 km/h about 83°. The camera then comes closer by p600 = 1 m * speed / p311.
- **Direction** follows the front of the car (0.0328 a step, about 0.25 s), in a slide 0.3 of the slip angle is added, in the air and in a spin the camera is pulled as if on a string.
- **Tilt** comes from the path of the last 5 m, not from the body, so braking does not rock it. Shaking comes from vertical acceleration and noise.
- C: chase, bonnet (p535-p537), bumper (p327-p329, car hidden). **Measured in the running game on 2026-12-28 (Challenger, Desanne):** the bonnet looks 2° up (p567), its angle goes from p544 = 85° to p563 = 92.5° at p564 = 160 mph (curve p562; 87.1° at 11 m/s, 91.1° at 41); the bumper looks 5° up (p566), always 80° (p543). Both are 0.30 m above their numbers. The bumper is measured from the box the car collides with: front + p329 - dent * p492; back: rear of the box - p329 + p32.
- **Sway and blows** (read and measured on 2026-12-28, `Ride`, `Shock`). Bonnet: the car's speed followed with 0.25 and with 0.05 a step, the difference in the car's axes * (0.015, -0.01, -0.01), up and ahead not below -0.025; it tips by the turning about the length axis * 0.05, followed the same two ways. Looking back its angle is p544.
  A blow (change of speed from 0.5 m/s) pushes a spring: chase whole, back with 2, at most 0.5 m; driver's head half, back with 3, at most 0.1 m; both eased 0.2 a step. Head: eye by (-1, -0.7, -1) of it, turned by -x about the car's length axis and -1.5 z about its cross axis, but the game takes these world axes for those of the picture. Chase: parts in the picture's axes * (1, -1, 1), taken as world axes, with a tremble of a quarter.
  Head: leans p443 of the car's lean, at most p444, followed with p438; it turns aside about its own top. Bumper: looking ahead with the stick the eye goes 0.3 m back. Chase in a bend: aside by p314 * sin * |sin| of the angle beside the car, 0.01 a step.
  Noise: the table is made from the start value 0x1E22B, equal to the game's to the last bit. A stick that was let go counts for 2 s as pointing ahead; bonnet and bumper read it every 7th step.
  The driver's eye of the Challenger, measured: 0.36 m left, 1.05 up, 0.19 behind the middle, level, 74.7° to 87°; p436 = 70° to p540 = 100° at p541 = 160 mph, moved ahead by p542.
  More numbers of the eye (driversf-forza, MIT, `handling.md` and `cockpit.md`; checked in the program where the point above says so): eye p430-p432 from the steering wheel (marker 47), looking at p433-p435, 70° (p436) up to 100° (p540), roll p438 and p443, back p451-p456, to the sides p458, p583, p584; bonnet back p545-p547; the game's modes: 1 chase, 3 bumper, 4 eye of the driver, 9 bonnet. Mine: stopping at walls.

## Instruments

- From the game's files: digits, letters (Agency FB from `Fonts.fchunk`), brand and model plates, the car's arrow, places of garages (`garages/data/data.lua`).
- Places, shapes and colours were measured on two pictures of the game at 1280x720, because the SDFF scene "Master" has not been read.
- **The yellow bar is the state of the car, not the engine speed.** The grey one is for abilities.

## Picture effects

Order and formulas from the shaders in `SfxMisc.fchunk`, values from `moods.lua`, constants from `Driver.exe` (`0x5DC580`).
- **Grain**: the game's noise texture, pixel by pixel, in another place each frame, strength 0.25 / (brightness + 0.3). Confirmed on 38 pictures of the game (correlation 0.63-0.97).
- **Dark frame**: (1 - 0.6 * d²)², d grows over the last 40 pixels.
- **Exposure**: mean of the logarithms of brightness, 2 in a dark picture and 1.5 in a bright one, reached slowly (0.0247 a frame).
- **Glow**: what is brighter than the mean + 0.5, blurred, added with a weight of 0.1.
- The clean PC version has a final shader without the colour table, grain, frame and brightness correction. The mod `PostProcess_Enable_v1.5` replaces only that shader.
- The game has shaders for blur by depth and by speed. It is not known when it uses them.
- Smoke: texture from the game (`SfxParticles.fchunk`), amount by the game's formula (`0x8B9C40`), movement is mine.

## Log format

Records one after another: `{u32 'DSFR', u16 type, u16 agreement, u32 size, u32 step, u64 QPC}`, then data. Types: 1 start (JSON), 2 the player's car (state and controls before and after the step), 3 another car, 4 specification, 5 event, 6 the player's object. Layout: `dsflog.py`. At most 2 GB for a session.

## Bumps of soft ground (2026-12-30)

0x8ABD00 lifts or lowers the point where the ray of a wheel hits, by one octave of the game's noise at half of x and z, times 0.8 and the height of the kind of ground (table at 0xE37564, 0x20 bytes a kind): 0.25 m for kind 2, 0.20 for 3, 8 and 11, 0.15 for 4, 0.10 for 21, 30 and 56, otherwise nothing; never below -0.15 or above 0.4 m. 0x8C2080 takes it off the distance. Ours: `surface_offset` in `vehicle.rs`; held against the running game with 558 contacts, at most 6 mm apart (`check sand`).
