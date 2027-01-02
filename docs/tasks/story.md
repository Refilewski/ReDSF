# Missions, the story, everything to play

Historical planning notes below describe the earlier engine. What is built: the last chapter. Facts: ../missions.md.

Counted in the game's own scripts on 2026-12-28 (`gamelogic/progression/data`, `ScriptsCompetitive`, `ScriptsSplitScreen`):

| | In the original | In ReDSF |
|---|---|---|
| Story | 65 missions and tutorials in a prologue, 7 chapters, a finale and an epilogue | the first 2, with their films |
| Challenges | 36: 12 races, 7 stunts, 5 time trials, 2 escapes, 2 drifts, 8 action (13 of them out of films, for the tokens) | none |
| Activities | 50: 12 takedowns, 10 races, 10 stunts, 9 checkpoints, 5 team races, 4 escapes | the 9 checkpoints |
| Dares | 80: 49 stunts, 31 of speed | all 80, from their signs and the menu |
| Film tokens | 130 | all 130, they only pay money |
| Garages | 10 | all 10, without upgrades |
| Moods | 19 | all 19; outside the story only by hand |

- [ ] An engine for the original missions (`rebase/missions/`; mission 1 runs to its end on stand-ins)
- [ ] Mission 2 runs to 127.5 s and stops at `world.lua:311`, a radius that is missing (`../missions.md`)
- [ ] Which version of a script the game loads when two packages hold different ones (13 of 92 paths, among them both first missions): look in the running game when a mission starts (`../missions.md`)
- [ ] The order that costs least: dares (80, in free driving, small goals), then activities, challenges, the story. **How the game judges every kind of dare and pays activities was read on 2026-12-29** (`../missions.md`, "Dares and activities"; the list of all 80 with their conditions and numbers comes out of `dareprogression.lua`, 2026-12-30): ready to be built, a chain of conditions fed by a table, first those that ours can count already (jump, drift, speed, near misses, distance)
- [ ] The flashes of the minimap's frame (`minimap_flash_*`): in the game's scripts only the mission "Exposition takedown the getaway" (`iMinimap_flash` 2) and, for 4 s, the start of a chapter before Takedown is unlocked (4, until the map is unfolded) switch them on; an ordinary chase does not
- [ ] A car's own limit of damage (0x8D11C0, read 2026-12-29): with a bit set it is never damaged beyond its own number, so a mission can keep it from being wrecked. Ours has always 1 (`damage.rs`)
- [ ] What the first simple mission needs from the engine (GPT 2026-12-29, from the game's scripts): players, cars and places that stay valid, a clock, a queue of callbacks; tasks begin in group 1 and report single goals and their end apart, with the condition that ended them; a failed task alone does not end the mission; the callback of the result runs even when no result is shown. First test: the garage tutorial (`tutorialgarage.lua`)
- [ ] Doors of abandoned cars (0x77ADA0 by 0x77FD60, confirmed in our database 2026-12-29): when the car appears, front left and front right each open fully with a chance of 40 %
- [~] **Red lights after the game** (2026-12-31, `roads.rs` `clock`, tests `roads::lights`): the lights are now read from AIEX 0x100 (1908 records of 64 bytes, each sits exactly on the road end named at +0x34; phases at +0x20..+0x2C; +0x30 is 0 or -13 and says which of the two directions). Ours puts lights only where the game has them: 472 crossings, 1362 ends on roads for cars. Every record in the file has the same 10, 3, 10, 3 s, so per-crossing times change nothing yet. Longest stop in `check roads` fell to 25 s (was 47). `check roads` passes again: a pushed car with one corner over the edge of a deck sank through it (the freeway near (-1716, -3935)); now it sinks only down to the ground under its middle (`traffic.rs` `slide`). Queues coming off smoothly: not done
- [ ] Hints from xob0t's notes, **still not confirmed** after a second look: people look around 20 times a second and flee in one of eight directions (what runs every 50 ms is their animation, 0x576510)
- [ ] Cutscenes (the reader is there, `../film.md`; what is missing: the list in the film engine below, step 6), then the whole story
- [ ] With it: several saves and copies of them, difficulty, cars that are locked

## Pull request 13 (masterpasta2009, Lewis Vigus)

Rewritten and merged by hand on 2027-01-01: what was good (reading the game's scripts, roads, rays) is in, see the last chapter. Its audits "180/180" and "80/80" proved only that a mission starts. The speed it gave to the scripts was 2.236 times too high; the same mistake is still in `rebase/missions/world.lua`. The request is still open on GitHub: nothing was answered there.

## How dares could be built (proposed 2026-12-31, not agreed to)

For them: played in free driving, without scripts of missions, cutscenes or actors; the rules are read (`../missions.md`, "Dares and activities"); jump, drift, near miss and overtaking are counted already (`stunts.rs`), money, signs and saving exist (`goals.rs`, `progress.rs`); the list of 80 can come from the player's own copy (`media.rs` reads tables out of compiled scripts). Activities and challenges need the same chain of conditions. Against: players ask for the story first.

1. Read the 80 entries of `dareprogression.lua`; a test counts 49 stunts and 31 of speed, by chapter 1, 11, 12, 12, 12, 12, 12, 8.
2. The chain of conditions as a module of its own without card or sound, tested with made-up events: a break of A clears B and C.
3. First kinds: jump, drift, speed, near miss, distance. 4. Sign, panel, timer, reward, saving. 5. The other kinds, each with a script in `rebase/compare/plays`.

Finished when one dare of each kind says "won" and "lost" in the same second of the same drive in the original and in ours.


## Missions in the engine

`src/missions/` runs the game's own scripts, read from the player's copy, in a Lua 5.1 of their own beside the Luau of the mods (Luau cannot read the game's compiled scripts). Begun by masterpasta2009 (Lewis Vigus) in pull request 13, rewritten on 2027-01-01.

| File | For |
|---|---|
| `mod.rs` | what the game asks for: dares, steps, blows, results |
| `lua.rs`, `bridge.c`, `prefix.h` | the only unsafe code: every call into Lua is protected, no panic and no longjmp crosses the border |
| `scripts.rs`, `natives.rs`, `world.rs` | the packages, the engine's names in them, roads and rays |
| `host.lua`, `dares.lua`, `markers.lua` | the engine as the scripts see it |
| `markers.rs`, `../map/gates.rs`, `../hud/gates.rs` | the yellow gates |
| `../playing.rs` | the hooks in the game: menu, task, blows, money |

**A function of the engine that is not built stops the mission and is named.** `host.lua` lists which may be missing because they only show, play or record something. A dare with a condition that is not built is not offered: all 80 are in the game (79 in a test without the props of the city; `missions::tests::what_is_not_built_says_so` prints them).

- [ ] The same drive of dare 402 in the original and in ours: when it is won, when lost, which blow counts (ours: speed times mass against 4000)
- [~] The big yellow signs (the user, 2027-01-01: "te takie żółte marki na mapie duże beacony"). The game has three kinds; which one the user means is not confirmed:
  - [x] 2027-01-01. The yellow and black column into the sky at a place to go to (style "Hotspot": models 8 and, beyond 400 m, 173; 15 on the map). Drawn by the game's script; a place counts from 20 m. No mission that uses it runs yet, so it is only seen with `--beacon`. Missing: the dark disc on the street, its beat (Pulse), the sign at the edge of the picture
  - [x] 2027-01-01. Dares in the city (blue in the game: column 275, picture 271; `missions/places.rs`, `goals/dares.rs`): seen from 300 m, invites from 25 m, Focus begins it. All 80; a won one goes. The 300 m are the game's own (0x845C50); the fade there is a guess
  - [ ] The yellow signs over the cars of missions (`mfeedback.lua`, models 292 to 299, locked 83 and 85), and the signs of the 50 activities: not put up, because none of them can be played
- [ ] When the original takes a gate as passed; ours: over its line, within half of the road
- [x] 2027-01-01. A dare pays once, also after a new start (`Progress::won`); the menu writes "Won" beside it
- [ ] Nobody played a dare in the window yet, nor in traffic (begun from its sign with the key, without a window: 302)
- [x] 2027-01-01. **"Dobra rób dares do końca"** (the user): the game's panel (task, bar, clock), "press ... to retry dare" with the key, the screen of a won dare with its picture, colour and five seconds, OBJECTIVE in the place of HINT with the dare's own hint, the sounds. All of it from the page "Master" and the scripts (`hud/dare.rs`, `dares.lua`), compared by eye with pictures of dare 402 in the running game. Until the first dare is ever won a lost one begins again by itself, as in the game.
  Tests: `hud::dare`, `missions::tests` (a_lost_dare_asks..., without_an_answer..., before_the_first_win..., the_end_stands_five_seconds...), `compare/plays/dare_lost.play`, `dare_won.play`.
  Left: the speed of the running text is one unit for a picture of the page, taken as 60 a second and not measured. The sounds HUD_Online_Timer_10Seconds and _0Seconds are not in the game's package, so they are silent there too
- [x] 2027-01-01. Six willpower dares read the earnings of `Stunts`, independent of the purse. Four prop dares use only new hits reported by `Props::car_from`. 105 won and lost on a strip of bollards, 306 won from landings, 318 filtered by the lanes of real roads. No comparison with the running game.
- [x] 2027-01-01. The game now sees the current velocity in both its car and its script wrapper, and displayed speed uses the speedometer curve in m/s. First-person views, overtaking and near misses, active boost, handbrake, vehicle filters, bumps against different cars, jumps over traffic, rolls and driving against traffic use the physics, controls, AIEX lanes and the game's own scoring callbacks. Tests include 401 with 15 cars on a flat strip and 106 with repeated contacts. The exact pass geometry and lane transitions still need measurement.
- [x] Shift retains script identity when returning to the same car, including a car handed back to traffic. 112 and the four multi-car speed dares have tests for changing and reusing vehicles of the same model.
- [x] Actual wheel contact on the ramp truck deck starts a ride. Leaving it in flight checks both speeds separately. 303 won with three physics launches using separate cars on a test strip. Clearance and velocity thresholds still need a live comparison.
- [x] 2027-01-01. **"zrobi przyczepy holowanie i thrill cam"** (the user): the last 7 dares. Trailers to drive under (411, 417) and towing (205, 118): `../WORLD.md`, "Trailers and towing"; Thrill Cam (403, 405, 412): `cameras.md`. Tests `trailers_count_every_car_once`, `towing_needs_something_behind`, `thrill_cam_has_to_be_owned_and_on`: the scripts win and lose them, with made-up events. Without the Thrill Cam its three dares begin and say that it has to be bought, as in the game
  Left: nobody has driven one of the seven to its end, and 85 mph with a car on the hook is only known from a test on a flat plate
- [~] 2027-01-01. **"No to na co czekasz miałeś zrobić całe dates"** (the user): the rest of the dares. Built:
  - the panel between key and start with its own camera, buttons and fade (`goals/preview.rs`, `hud/preview.rs`), also in Shift; its tune; the line of the reward 2 s after a first win, the purse waits for it
  - what a dare needs ("perform this dare in a taxi", "buy Thrill Cam..."), said by the game's scripts in the middle and behind HINT (`dares.lua` `overhear`)
  - the dark disc on the road, 7.5 m, laid on the ground with 16 x 16 points (0x52AEF0), also under targets of missions (`map/hotspot.rs`); signs of dares now stand in Shift too
  - marked cars: a sign over the roof within 100 m, on the map within 300 m (0x75F9C0), four arrows beside a trailer within 150 m (0x75CEE0) (`missions/marked.rs`)
  - a towed car hits others, and the scripts are told (`Traffic::shocks`, `Blow::behind`). Blows of the towed one against walls are not built
  Ran: `cargo test --release --lib -- missions::tests` once (36 good, 3 failed), those 3 repaired and run alone, good; tests of disc, trailer and hud good; pictures of disc, Shift, taxis and trailer looked at.
  **The force of a hit** (2027-01-01, the original muted, saves copied before): the same wall with the same throttle gave 9,953 to 12,680 N·s there and 6,219 in ours, which left out `vehicle::BODY`. Now 10,776. Walls and cars go through the same function (0x4996D0), and the police and the money read the same number, so all of them changed. A hit ends dare 402 from 4,000 on.
  **Checked after the last edits:** `cargo test --release` 381 and 37 good, `try.py` 28 scripts good, `dev.py check` good. `test.py --changed`, before the force was changed: of 10 that failed crowd, telemetry, intro, window, scripts and safe options are good when run alone; police, distances, legs and data failed; repaired on 2027-01-01 (`../DONE.md`, "Four tests").
  **To do next:** 1. `shots.py`. 2. The original beside ours, muted: a hit with a car, 402 won and lost, speed of the text, angle and fade of the preview's camera, sign, disc and arrows. Winning there may write into the user's save: compare it with the copy.
  To look at: `--dare 402 --dare-pose 3 --frames 200` the panel (with fewer frames it is not there yet), `4` beside the sign, with `--shift 0` from Shift; `--traffic 250 --dare 411 --model 123 --ram 0.1` behind a trailer
- [~] **The story beside the original** (the user with pictures of the original, 2027-01-02). In the user's words:
  - [x] "nasza gra nie ma trailsow np w aucie jericho": the cars a mission is about draw two light trails, 4 m long, in the colour of their marker (`targetstyles.lua`, "Light trail"; `target.rs`, `events.rs` `story_beams`). They shine from 15 mph, whole 20 mph later. By eye: how strong and how wide (0.11 m)
  - [x] "krazka i na mapie znaczka": signs of the kind "Target" are drawn, of one size, with the distance over them, and the car's arrow on the map (`markers.rs` `targets`, `playing.rs` `draw_targets`). Outside of the picture they wait at its edge. Left: the arrow beside a sign, the beat of Pulse, `proximityFlash`. Size of the figures measured on the user's picture, not in the game
  - [x] "fabula liczy wp od poczatku": the whole prologue has `blockWillpower` in `missionprogression.lua`; what counts is now asked of the scripts. Split screen shows no lines of willpower either (`splitscreenlaunch.lua`)
  - [x] "musimy forcowac pogode na default i efekty misji zmieniac i pore dnia bo np noc mialem": a mission puts on the mood it names, by day and dry; afterwards the player's own comes back (`mission_weather`). Left: the blue activities, and the moods of each place in split screen
  - [x] "w oryginale nie ma napisane ze autodrive": "Automatic driving" is gone
  - [ ] "nie ma napisow": subtitles of what is said. None anywhere in ours
    Read 2027-01-02, no code yet. A film's number in `subtitles.astd` is the CRC-32 (the ordinary one of zlib) of its file's bare name in small letters with `.bik` (0x76C0B0, 0x450640): 187 of the 207 films have an entry, the rest are mostly logos and films without words. Format: `../FORMATS.md`, "Subtitles". The time is that of the film's picture (0x4963B0), a line without an end stays as long as the voice, 7 s in a film (0x4958C0). Shown only when bit 1 of the settings is set.
    Next: a reader with a test (the films' numbers are found), lines drawn over films in `story_frame`, a switch in the menu. Speech while driving has its number in the list of events (0x731000), and ours plays no speech yet.
  - [ ] "w kamerze 1 osobowej nie mamy rak": hands on the wheel in the driver's eyes, also `cameras.md`
    Read 2027-01-02, no code yet. The game draws arms of their own, not the driver, everything in `character_global.fchunk`: skeleton `skel_ica` (46 bones: 0 Steering_Root, 1 Wheel_Root, right 2 to 23, left 24 to 45), Tanner's shape in MODL with the number `0012652B C3BCE228` (bytes as in the file), others `C0127E68 1A35BB29`; table at 0xF07750. Graphs `SportsSaloon`, and `Truck` for cars with pose 3 in VSCT; 47 tracks.
    - Where: the hub of the wheel (marker 47) + (0, p538, p559), turned round the column by the angle below (0x5743E0, 0x514150). The wheel itself turns with Wheel_Root of the same pose (0x5676B0).
    - Steering (0x5756E0, 120 a second): wanted = steer x clamp(1 - (v - 10) x 0.0225, 0.55, 1), v in m/s as far as read, plus a shake; 0.05 of the way each step, then at most 0.015 a step, 0.0075 away from the middle.
    - s up to 0.25: state Normal, its moment = 2 s + 0.5, root turned by 6.982 s rad. Beyond: HOHRight or HOHLeft (hand over hand), moment = (|s| - 0.25) x 4/3, root stays at 1.7456 rad. Coming back: SLIPright, SLIPleft.
    - Normal mixes three clips by the lean (sideways acceleration x 0.025, 0.1 a step, in the middle below 3 m/s). Hand brake, horn, gears, blows and Idle after 5 s are states with events of their own (0x574A10, 0x575150, 0x574FE0).
    Next: read the shape and both graphs (`Graph::read` refuses states with several clips), pose, draw when `cabin()` is set, turn the wheel with it, test and picture.
  - [ ] "nie wiem czy ich mamy jak gadaja": the two heads at the sides of the picture while they talk. Not looked at yet
  - [ ] "nie mamy ze auta rozwalaja propy bo np lecialo auto i przelecialo barierki": cars that drive do push props (`Props::other`, every loose car). Likely a car of a film, where nothing pushes them; which one is not known
  - [ ] "mozliwe ze wybuchow nie mamy": right, there are no explosions
  Tests: `story_jericho.play`, `story_weather.play`, `markers::tests::a_target_is_seen_and_waits_at_the_edge`. No comparison with the running game
- [~] **"also give missions to codex", "i mean we want story mode and blue side missions"**, then **"teraz ty przejmujesz robote codexa"** (the user, 2027-01-01): the story and the blue activities, see "The story and the blue signs" below. `../ReDSF-codex-missions` is only kept to look at; its report is `FINDINGS.md` there

To look at: `--shot x.png --dare 402 --gas 1`, with `--dare-pose 1` the question after a loss and with `--dare-pose 2` the end, `--shot x.png --course SpeedRoute --gate 1 --before 45`, the same with `--beacon` for the column of light.

## The story and the blue signs

Begun by Codex, taken over by Claude on 2027-01-01. Nothing of it was compared with the running original, and nobody has played it in the window.

| File in `src/` | For |
|---|---|
| `missions/campaign.rs`, `.lua` | the story: one session of the game's scripts, step after step; films, the cars of the scripts, a lost step |
| `missions/chauffeur.rs` | drives a car along the streets of a route, to a place or behind another car |
| `missions/trial.rs`, `.lua`, `race.lua`, `objects.lua` | one activity: gates, clock, result, props of the mission |
| `missions/activities.rs`, `playing/blue.rs`, `hud/activity.rs` | the blue signs, card, result, again |
| `playing/events.rs` | both of them in the game: film, seat, other cars in the traffic, retry, saving |
| `righting.rs` | a car on its roof |

- [x] Steps 1 and 2 of the story, from Play game > Begin story: film, drive to three signs, film, behind Jericho into the alley. Lost: Enter tries again without the film. `BUILT` in `campaign.rs` is the last step that is offered; the finished step is saved (`progress.rs`, `story`).
  How far Jericho stays ahead is a guess of ours, and so are the lanes and speeds of `chauffeur.rs`.
  Tests `missions::campaign` (4) and `compare/plays/story.play` (both films and drives)
- [x] Checkpoint activities 1 to 9 from their blue signs. Only 1 was driven to its end with the physics; in the others a made-up drive passes the gates. `sign_checkpoint.play`, `sign_smash.play`
- [x] **"auto sie samo odwraca jak sie wywali"**: 1 s at rest or 4 s sliding on the roof, 1 s to black, on its wheels, 1 s back; damage stays, nothing breaks for 3 s (0x7F2970, 0x8CE5B0, 0x7F22C0, 0x8D7720, `vehicleselfrightingsupport.lua`). In Pure Race and Sprint Race it comes back facing the next gate (2027-01-02, `split_righted.play`); in the other races and missions of the game's list not yet. Left: how long the car rocks on its roof (measured 2027-01-02, see `DONE.md`), and the slide at speed: `speed` did not move the car of the original in `righted_slide.play`
- [x] **"rozowe blokady co jak sie w nie wjedzie to odwracaja i teleportuja auto w drugim kierunku", "mapa jest zablokowana i odblokowywana wraz z progresem fabuly"**: see below
- [x] Step 3, "pre crash chase alley" (built 2027-01-01): its film, 14 s in the alley, it cannot be lost. `BUILT` is 3.
  - The scripts give the start speed of 15 m/s (`kick`), hold the camera at the driver's eyes (`eyes`; the key for the camera does nothing meanwhile, the player's own camera comes back after it) and put out the "Bull run props" (`objects.lua`, `Campaign::objects`; the city carries them as in an activity)
  - **The car behind** (AlleyChaser, `Campaign::chase`, `chasing`): begins 10 m behind the player (0x81AB50) and rushes at twice his speed, at least 40 m/s; at 3 m it stops, from 6 m it lets go once he is faster than 35 m/s, then it drives 10 m/s slower than he until 10 m lie between them (0x81A500, numbers at 0xF305EC). Somebody who does not touch the gas is pushed to 35 m/s. The game moves that car along the middle of the alley without physics, ours drives there: how hard it pushes is **not measured**
  - **The text after 5.5 s** is number 170895, which the game has in none of its languages. Ours shows the key and the game's "LOOK BACK" (236725); what the original shows is not measured. The user remembers "LOOK BACK" from a texture: of all 2831 pictures (`rebase/ui/textures.py`) the nearest is "WATCH YOUR BACK" in `Locale/*/billboards.sp`, one of 11 pictures for the same billboard (one UID); no script names it
  - **Instruments** (the user asked, 2027-01-01): in missions 1 to 3 the game shows no speed and no damage (`showHUDElements`, `currentProgression <= 3`), no bar of the boost (not unlocked), no HINT (`hintBlockedInMissions`) and allows no abilities (`blockAbilities`). Only the small map stays. Ours the same: `Campaign::bare`, `Hud::bare`
  - `Atlas.JerichoAlleyWayActive` is not built: what it does to the road is not read
  - Tests: `missions::campaign`, `story_alley.play` (only this mission), `story.play` (all three; traffic is by chance, so the driver of the test loses Jericho now and then and tries again)
- [ ] The other activities, kind by kind (smash, chases, escapes, races with rivals, team races), a sign only where it can be played; then the 36 challenges and the yellow signs
- [ ] Talk during the drives, the arrows and warnings of a race

**Checked 2027-01-01, locked districts and mission 3:** `cargo test --release` 412 and 37 good, all 34 scripts of `try.py` good (`story.play` 6 of 6), groups lua, code and compare good, `shots.py` 17 pictures unchanged, `dev.py check` good; `story_alley.play` once more after the instruments were hidden. Not tried: the window, keys by hand, voices; nothing of it stands beside the running original yet.

**Learned.** An engine function that is not built stops the mission and is named, except between two steps, where only screens and loading run (`mission_lenient`). The scripts' alley is shut by three pieces of the city: `DOORS` in `map/hotspot.rs`, opened by `World::open`. The game's routes name their streets in order.

### The pink barriers and the locked districts (built 2027-01-01, not committed)

The user's decision: free driving is always the whole city ("full city sandbox"), locks are "only in missions and story mode, and freeplay is separate". So an old save without the story loses nothing, and after a mission or Esc everything is open.

How it works: the scripts set `CityLockManager.CityLockState` and `CityLockActive` for each step, `campaign.lua` hands the name on, `Campaign::lock` holds the lock, `Game::lock` gives it to everything else. None: the whole city.
- **Reader** `locks.rs`, format in FORMATS.md, "Locked districts"
- **The edge** (0x7A83D0, 0x7D18E0): at 0 m text ID:236676, sound 0x8292AB57, 1 s to black, the car stands on the street behind the nearest barrier, half its length + 7 m in, on the lane away from it, farther on when another car is within 5 m (up to 20 times), 1 s back. Without a street there: the last place 100 m or more inside, turned round. What is broken stays broken; meanwhile nobody steers
- **Barriers**: models 102 (wall) and 103 (stripes), colours, size, fading from 8 to 80 m and at most 12 as in 0x7CFD00. The wall's material `zapshieldzone_distortion` is drawn with our shader of the token's veil: its numbers are the game's, how they go together is a guess
- **Traffic**: no car comes onto, turns into or stays on a closed road (0x410680)
- **Maps**: streets outside are darker by the game's own mask. The four numbers of the small map are the game's (0xD97E70), how its shader joins them is a guess. The large map uses the same ones, the original has others there (0x7D04A0), not read
- **Signs** of tokens, garages, dares and activities outside are hidden, on the maps and in the city
- **Shift**: the place in the middle stays 3 m inside (0x7C0500), cars outside or leaving within 2 s cannot be taken (0x7C2D90). Only unit tests: no mission built so far has Shift

Tests: `cargo test --release --lib -- locks:: shift:: campaign::`, `try.py story_edge` (`edge 20` drives at the nearest barrier), `try.py story`.

Not measured yet: the barriers, the maps and the return beside the running original. Not built: Tanner's "CityLimit" after the return with Shift unlocked.

Locks by step (`cityLocking` in `missionprogression.lua`, names begin with `CityLocking`): step 1 Level11_Exposition_Part1, 2 Level12_Exposition_Part2, 3 Level1, 4 Level_WAKEUP, 5 Level_Ambulance, 6 to 9 and chapter 1 Level1, chapters 2 and 3 Level2, 4 Level3, 5 to 8 Level4, epilogue Level_Epilogue. After the story a mission without `cityLockingRequired` gets Level4 (`chapterloadingflow.lua`). `UsePhysics(false)` in `offlinelaunch.lua`: solid walls are for online only
