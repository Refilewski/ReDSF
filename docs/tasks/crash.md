# Particles, dents, sparks and glass of a crash

The user, 2026-12-31: "zrob reverse engineering czastek wgniecen iskr i szyb albo poszukaj w plikach gry bo cos mi sie nie zgadza". **Found out; bits, sparks, lamps, scratches and the look of dents are in the engine since 2026-12-31.** Dust and tyre smoke are not. Everything below was recorded in the running game or read in its files, unless it says otherwise. Recordings: `rebase/code/out/calls/fx_wall.calls`, `fx_blow.calls`, `fx_fast.calls` (not in git). v: speed in m/s, a step: 1/120 s.

## Events (`SfxParticles.fchunk`)

| Event | Effects |
|---|---|
| 1 smallCollision 8d7eb214 | collision_frags_larg, collision_frags_smal |
| 4 sparks 39d103f5 | sparks, sparks_cloud |
| 0xA collisionSmoke cb0c63ef | collision_dust_small, Collision_Car_Sparks (the one whose uid ends in 70f480) |
| 0x17 lightSmash 72f8cd12 | headlight_glass |
| glassSmash 7e3c82a1 | in ours already |

Numbers of an effect: `python rebase/code/effects.py NAME`.

## The rules

**Which one.** Speed along the normal of the contact 5.75 or more: event 1. Less, and slide² 2 or more: event 4. Otherwise nothing.

**Event 1** (0x886370, 0x526B40), once a blow. factor = 3.8 * min(vn / (mass * BODY), 1000) + 0.05, BODY as in `vehicle.rs`. Rate 5000 * factor (335/s at 13.4 m/s), at most floor(300f) = 20 large and floor(500f) = 33 small. Direction: the car's velocity after the blow. Added speed 0.425 * v'. Against another car v' = v; against what stands v' = v - 2(v.n)n with v in the world but n in the frame of the car (the game's own mix-up): v (10.12, .085, -6.637), n (.221, -.011, .975) gives (12.0, -.007, 1.633). Small bits have twice the colour of the paint, large ones their own grey.

**Event 4** (0x883D20, 0x526840), every step, the same source goes on. f = 0.015 * slide + 0.05: sparks 250f/s (slide 12.45: 59.189), at most floor(334f) = 79; cloud 100f/s, at most 23. Own speeds and spread * (0.02|v| + 0.5), no speed of the car added, direction -unit(unit(v) + unit(slide)). Only on car metal or materials 9, 0xB, 0xE, 0x16, 0x17, 0x1A, 0x8B, 0x8E, and neither side soft (0x4990D0).
The spark itself is invisible (alpha 0), only its trail is drawn: 0x514EA0, 0x515550, 9 places a trail, scale 0.03, colour (1500, 700, 200) in light. In pictures at most single orange points; how it really looks is **not confirmed**.

**Lamps, event 0x17** (0x8831F0, 0x8E84A0): one for every lamp that breaks, at its place and in its direction, with the car's speed, 1500±400/s, at most 500, colour of the lamp: white (1, .958, .76), orange (1, .229, .001). Breaks when (a+b)/2 - (a-b) * x * 0.5 / (width/2) of its part is over 0.1, or the part is off. The lamp is dark from then on. In pictures these bits are what one takes for sparks. The table: `cars.rs`, 0x40 bytes a lamp: place +0, direction +0x10 (three numbers, no turn: the same as in the recorded events), number +0x28, colour +0x2E, kind +0x2F; a record belongs to a lamp when its i16 at +0x30 is 0 to 0x1F.

**Scratches** (0x8809F0, 0x887640; 636 calls), apart from the damage, not for blows from below (n.y > 0.707). k = 0.002 * slide² * (damage of this blow + 0.1), if over 0.01, a step (ours steps 1/240 s here: half). Parts within 0.35 m; times |cos| between the slide and an axis of the car by role: 4, 5 y; 35, 36 x; others z. a = x / halfwidth + 1, u = clamp((1 - (1-a)³) * a/2, 0, 1): low += (1-u)² k, high += u² k, at most 1. Recorded: slide² 155 gives .02164 (z) and .02278 (x); 145.6 gives .02047 and .02066.

**The sheet in the picture** (read in the shaders of `dngvehicles.sp`). s: scratch at the point; S = 2(1-s); d = min(4 * damage, 1).
inv = max(S, 1); A = 1 if S >= 1, else sat(alpha + S); mask = min(A, sat(blue + inv - 1)); shift = 1 + 2d(red - 0.5); tinted = tex.r * shift; a = mix(green, green * tinted, mask); colour = mix(a, mix(1, paint, tex.b) * tinted, mask); reflection * mask * shift.

**Only read, not recorded:** above 15 m/s along the normal (0x887850) 20 steps of event 0xA (0x86D190) and 52 solid pieces (0x510870).

**Smoke of tyres** (recorded): 0x15 handbrake; 0xB rate 7±1, at most 100, 0.75 of the car's speed (0x525BC0); 0xC wheel arch 500/s, at most 180, -0.1 of the speed (0x525F20). How hot, 0x877720: 0xB to max(0, (smoke-.6)/.4), .03 up and .045 down; 0xC to max(0, (smoke-.5)/.5), .01 up and .2 down.

## Pushing a car, and the glass (2027-01-01)

The user: "jak wjezdzam w jakies auto caly czas to zabiera mi hp i nie wiem jakos particlesy szyby dalej w grze mi nie siedza nie wiem cyz wgl takie byly".

**Health while pushing: fixed in the code.** `Damage::pass`, `hurts`, `end`, constants `MET`, `HELD`, `PARTS` in `damage.rs`; `crumple` in `main.rs`. In the running game a crash into a car cost 0.1727 in its first steps (11.30, 6.96, 4.18, 0.57 m/s), then 1.3 s of pressing cost nothing. Rule 0x8826A0, 0x87FBA0, 0x87FC80: a contact counts its ticks of 1/120 s, is remembered for 80 and costs nothing after 10; a blow above 5 m/s begins anew; against scenery only contacts at the side are held. The factor 1.15 is for cars, scenery has 1.0: ours had it the other way round, so the first blow against a car costs about 15 % more than before and a wall 13 % less.
Ran after the change: the tests of `damage`, a build, pictures. Since then all lib tests, `try.py` (23 scripts) and `both.py --again blow wall pressure` ran: after the three the damage is 0.006, 0.007 and 0 less than in the game. Not in ours: the factor up to 1.4 for a car hit in its side (+0x82F4), the table of classes (+0x7990), sliding along a wall at 20 m/s (0x87FC80).

**The glass is in the game** (measured: 13.5 m/s again and again into the wall at -412.25, 1989.42, 209.1, Challenger, pictures from the same eye). The same effect as ours: shards and a puff. Corrected on 2027-01-01, each measured in the running game:

- [x] **Light, the cause of "nie siedza"** (`debris.vert`): the city's light map from above and the sun of the mood in place of a flat 0.9. From the file to the card (0x520F60): x = (1 - range) * 4 - 2, y = 1 - factor. Test `shade_as_on_the_card`
- [x] **How a blow spreads** (`Damage::blow`). The size of the car is that of the box it collides with (1.864 x 1.061 x 4.698 for the Challenger), not of what is seen. With it the formula of 0x8858F0 gives what the game gave to 17 recorded parts, to 2e-7. A blow on a wall hits one corner of that box, not the middle
- [x] **Parts of the front and the rear** (0x88E310, 0x88C770, 0x8831F0): the program marks them by their role (the bits in the files are never set), and after a blow they take the dents of the structure under them (role 37; rear 39 or 38). So the bonnet stays shut
- [x] Cracks count at most 0.2 more a blow on each side. The windscreen bursts with the 13th blow, as in the game. Test `a_wall_as_recorded`: 14 recorded blows, front within 0.0004, windscreen within 0.0042

Left:

- [ ] The mirror breaks in the game, ours stays whole (pictures)
- [ ] Shards fly on with the car in the game; ours take the speed of the car, but it stood still in our pictures, so this was not compared

To look again: `ReDSF.exe --shot FILE --size 800x450 --car 62 --at "-417.48,1979.88,209.1" --eye "-421.32372,42.8,1980.65277,0.95052,-0.20937,-0.22953,38.05573" --style "look=original" --hit "0.932,-0.546,2.013,-0.17,0.078,-0.982,13.5;..." --frames 14 --every 2 --bare`. `--eye` is new: the camera of a picture of the original. `--then` does not move the pieces, `--frames` does. Scripts, recordings and pictures of the original: `rebase/compare/out/crash-2027-01-01` (not in git).

## To do, each stage useful alone

- [~] 1. Events 1 and 4: `crash.rs`, `../DONE.md`. Left:
  - the trail of a spark is a streak with our width and colour; the game keeps 9 places (0x515550)
  - other cars: how fast two met is taken as twice the share of one, right only for equal cars (`crumple` in `main.rs`)
  - a drive that was kept has only place and push of a blow: no scraping there, and bits fly with the car
  - 0.1 s in which a second blow counts as the first is ours; walls count as hard, their material is not read
  - our picture was not put beside the original's at the same place and moment
- [x] 2. Lamps burst and go dark, 3. scratches beside the damage, 4. the formula of the sheet (2026-12-31, `../DONE.md`). Left:
  - lamps of other cars and in replays are built and pass the tests, but were not looked at in a drive
  - in `fx_wall.calls` the same four lamps break as in ours, with the same directions and colours; their places are 2-3 cm apart, not explained. The other cars were not recorded
  - scraping of another car takes one contact a step, and its damage of the blow counts as 0
  - the light on the road of a broken lamp: not looked at, neither in the game nor in ours
  - our picture of dents and scratches was not put beside the original's
- [ ] 5. Dust and pieces above 15 m/s: record first. Smoke of tyres
- [~] 6. From `../ReDSF-timmy5` and `timmy6`: 4000 in place of 6931.7 and the pairs of wheels are in. Not checked: brakes of the Gallardo (p239). The limit of 0.2 is in, for cracks. Not checked either: whether the game puts the wheels of a file in another order before it pairs them by number (most files are not in that order; ours pairs by place)
- [x] 7. `WORLD.md`, `FORMATS.md`, `PICTURE.md` corrected

Tests: the numbers above (59.189, 79/23, 20/33, the example of v', the four of the scratches), nothing at a weak blow without sliding, bare metal only from scraping.
