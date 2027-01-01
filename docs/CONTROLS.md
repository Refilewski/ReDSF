# Controls: what the original does, what we have, what is to be written

The user's wishes of 2026-12-28, in this order. **All of it is written (2026-12-28)**, pads, wheels, gears, the depth of keys and the photo mode not judged by the user yet; the rest is looked up and planned here:

1. All our own keys go (weather, style and so on). The keys are those of the original game; the rest stays in the menu.
2. The camera of the car turns with the mouse alone, without a button held.
3. Pads of every generation, with all they can do: Xbox 360, Xbox One, Xbox Series; DualShock 3, DualShock 4, DualSense.
4. Steering wheels and shifters, and gears changed by hand.
5. Keyboards with Hall effect switches: how deep a key is pressed counts.
6. A photo mode.

For later: all cameras of the game 1:1 (`engine.md`, "To do").

## The original's assignments

Plain text in `Driver San Francisco/media/`: `InputControlSet1.txt` (keyboard and mouse) and `InputControlSet2.txt` (pad) are in use and hold what the user has changed; `defaultInputControlSet1.txt` to `3.txt` are the defaults, 3 is a second set for the pad and the base for wheels.
Form: `ACTION name`, then `BUTTON` or `AXIS`, one or two controls, `END`; `#` starts a remark; `NULL` is nothing. Read them where they are, never copy their text into the repository.

**Keyboard and mouse**

| Where | Keys |
|---|---|
| driving | arrows: steer, throttle, brake and reverse; Space handbrake; H horn; **Left Alt ram; Left Ctrl boost**; Tab the map further out while held; ` focus (hint, garage, dare); Enter opens the boot; X swaps cars (only in the game with others) |
| dev menu | right Alt, when it is on in "Beyond the original"; with a pad the last row of that page |
| Shift | **Left Shift** or the left mouse button; the car is taken when the key is let go |
| camera | B next view; A, D look left, right; S back; mouse: look round; right mouse button: switches that off |
| in Shift | W S A D or the mouse: move; sideways also turns the camera; arrows left, right: turn; **arrow down: higher (ZOOM OUT), up: lower (ZOOM IN)**; Z back to the own car |
| music | E next, Q previous, W pause |
| menu | arrows, Enter, Esc; X and Z extra; Q, E to the sides; I K J L scroll. Esc is also the pause |
| replay | Space pause; Tab back, R on; Q slow, E fast; A, D and arrows left, right cut the ends; its free camera: W S A D move, arrows look, C up |

**Pad**, by the names of Xbox

| Where | Buttons |
|---|---|
| driving | left stick steers, RT throttle, LT brake and reverse, B handbrake, left stick pressed: horn, LB ram, **left stick pushed up: boost**, A Shift, X focus (and swaps cars), Y map, A opens the boot |
| camera | Back next view, right stick: the direction to look in (down is back, never up or down), right stick pressed: back, RB switches the look off |
| in Shift | left stick moves, right stick turns; higher: right stick down or LT; lower: right stick up or RT (the game's `Zap_Up` goes nearer: `WORLD.md`, "Shift"); A takes the car, Y out, B cancels, RB back to the own car, LB slows down |
| menu, music, replay | cross or left stick, A, B, X, Y, LB, RB, LT, RT, Start. Music: cross right, left, down. Replay: Start pause, LB, RB jump, LT slow, RT fast, cross up, down: angle of view |

The second set differs: boost RB, cars LB and RB, focus cross up, in Shift RB swaps, X goes back, height on the stick the other way round.

**Feel of the sticks**, read in the program on 2026-12-28 (`input.readPad` 0x8564E0): nothing up to 0.2, full from 0.8, straight between; the left stick up and down from 0.4 to 0.8; triggers nothing up to 0.2, then straight to 1.
Boost with the stick starts above 0.8, ends below 0.2, at least 0.5 s between two (`controllerinterface.lua`). The wheel of the car follows a **key** at 0.09 a beat, 0.18 on the way back and on the first beat to the right (0x899600); a **stick or wheel** works at once and even a beat ahead, 2 · now - before (0x899970); both together: opposite ones add up, of two alike the larger counts (0x899580). `hands_on` in `vehicle.rs`, 2026-12-28.

**Wheels.** The game knows nine: Logitech Momo Racing, Momo Force, G25, G27; Thrustmaster RGT Pro Clutch, Ferrari GT 2-in-1, 3-in-1, F430, Universal Challenge. Each has a folder `Input/0x<maker>/0x<product>` with its buttons (`ControlSet3.txt`, names like `STICK_DI_X`, `BUTTON_DI_07`) and `ForceFeedback.ini`: centring that depends on the angle, damping up to a speed, shaking for boost and ram, a blow with a length and a least damage, dirt and cobbles, strength, sensitivity and dead zone of wheel and pedals.
**The original has no gears by hand**: no control file has an action for them. Only the animation of the driver knows such cars (driversf-forza). So these keys and their rules are ours.

No action turns the car back on its wheels: it happens by itself (`engine/src/righting.rs`). Not looked up: what the pad feels and when (`AkRumbleControllerXInput` 0xEC8850: it comes from the sound engine).

## What is written

- `controls.rs`, in the library and without a window: the actions (`Action`), the original's defaults for keys and pads as our own tables, and the reader of the user's `InputControlSet1.txt` and `InputControlSet2.txt`, which win. An action the file leaves out, or gives a key we do not know, keeps its default; `NULL` takes the key away; the menu always keeps Esc and Start. Names of keys that no file of the game uses (F1-F12, digits) are guesses.
- **The user's own wish stands above the file** (2026-12-28, after driving with the original's keys): **W S A D drive, the arrows turn the camera** (left, right, down: back, up: higher), M music on or off, because W is the gas. In Shift the game's keys stay: W S A D fly, arrows turn and change the height.
- `config/keys.txt` next to the program stands above both (2026-12-28, `Controls::own`): a line for each action, its name in `Action` and one or more keys, for example `Gas UP`. `NONE` takes the key away.
- **The page "Keys" changes them** (`Controls::put`, `Act::Key`): Enter on an action, then the new key, which takes the place of all it had. Esc, a click or a button of the pad leaves it as it is, so the left mouse button can only be given in the file; Esc and F11 cannot be given away. When another action has the key and both count at the same time (`Action::when`: in the car, above the city, always), the two change keys, or the other one is left without; the line below the list says so. Written into `config/keys.txt` at once (`Controls::text`): only what differs from the game's own keys, and what the player wrote beside it stays. "Keys as they came" takes these lines out. Buttons of a pad cannot be changed here yet. Tested on macOS with keys put into the loop of the window, not with a keyboard.
- `main.rs`: `game_key` (a key goes down), `Input` in `play` (keys that are held), `glance` (arrows, right stick, mouse; the sums are in `camera::Look`). Shift goes up when its key goes down; above the city the car is taken when the key is let go. The page "Keys" of the menu and the hints come from `controls`, so they show the user's own keys.
- On macOS the mouse did nothing until 2026-12-28: the program kept its own note of being in front, which was wrong after the start. Now it asks the window.
- The mouse is held by the window while driving, with the free camera and in Shift; not in the menu, nor in the film editor. The right button switches the look off.
- **Looking around as in the game** (read on 2026-12-28, 0x5B01E0, 0x5B0A90, 0x5CD7F0, 0x5B4AF0, 0x5B5D60; `camera::Look`; not judged, no pad tried by Claude):
  - The stick points where to look: up ahead, aside to that side, down back. It never tilts the camera. A turn of more than 0.5 rad is a jump, a small one is eased by a tenth in a step of 1/120 s; the angle counts from the car, not from the lagging camera.
  - The mouse turns only the camera behind the car, and only around it: counts x sensitivity x 0.0025 rad in a step of the camera. It stays for a second, comes home in the next one, also while the car stands. On the bonnet, the bumper and in the driver's eyes the game does not read the mouse.
  - **Measured in the running original on 2026-12-30** (`compare/mouse.py`, Frida gives the counts): up and down move nothing, neither the height of the camera (0.000 m) nor its tilt. Sideways ours follows the game within 0.023 rad in three moves (5, 40 and 150 counts a step; test `camera::tests::mouse`). That a very quick move lets the camera wait and then jump (65 degrees in one step) is the original's own. So the free mouse of pull request 7 (both ways, no jump) is only a switch, off by default (`WORLD.md`, "Beyond the original").
  - On the bonnet and the bumper: 90 degrees to each side, back from a fifth of the way down; the stick up narrows the angle by 40 %, also in the driver's eyes.
  - The trap: `Camera_LookUp` in `InputControlSet2.txt` is the stick pulled **down**. The camera of the car does not use that line; ours did, so it looked up instead of back.
  - Not known: how many steps of the camera one count of the mouse lasts (two are taken, as at 60 pictures a second). The sensitivity is set in the menu since 2026-12-29 ("Controls", "Speed of the mouse", 1 to 100 %, 50 % at first; the fourth number of `config/controls.txt`); it does not change Shift, the free camera or photos.
- Ours, not the game's: the speed of the mouse in Shift (1100 pixels a second are full speed).
- In Shift the mouse moves the player over the city, as in the game (the user, 2026-12-28); the wheel changes the height too, which is ours.
- Our own keys are gone. What they did is in the menu (new there: Indicators). F11 stays for the full screen. The film editor keeps its keys (`key`, `picture_key`), it has no counterpart in the game. Free camera: W S A D, arrows and mouse, C up, Ctrl down, Shift faster, Space time, B back.
- The key ` gives a hint as long as it is held (2026-12-29) and Tab held unfolds the map (2026-12-28, `WORLD.md`, "Tokens, garages, money, the map"). On a pad the hint is X (the game's `Focus`, also read from the user's file); with gears by hand X shifts down instead.
- **Pictures of the buttons** (2026-12-28, not judged): `controls::icon` gives a letter from `media::ICONS` (0xE000) on, which every font of ours and the texts of the game's own page draw from `assets/pads.png`. It is made of 54 pictures of "Input Prompts 1.5A" by Kenney (www.kenney.nl, CC0, `assets/pads-license.txt`; from github.com/Maaack/Kenney-Input-Prompts, commit 68c6f1b), 64 pixels each, the gaps in letters and sticks filled dark. Order: Xbox (15 buttons, 8 halves of sticks, LT, RT), Sony the same, then Select and Start of a DualShock 3, Create and Options of a DualSense. The game has its own, only for Xbox (`FORMATS.md`, "Interface").
- **Missing:** boot (Enter), swapping cars (X): the engine has none of these yet.
- **Tested:** `cargo test --lib controls`, and `check_window.py` presses the new keys and the old ones, which must do nothing. Not tested: the held mouse, because the tests run beside the screen, where the window never takes it.

## Plan

**Pads and wheels through SDL3** (allowed by the user on 2026-12-28; `SYSTEMS.md`, "Order", 1). *From memory, check while writing:* it reads every pad named below, with rumble, the motors in the triggers, light, gyro and touchpad, and drives wheels through its part "haptic"; the triggers of DualSense that push back get a report of our own through it. Points 3 and 4 say what each device can do, and the way without SDL3 where it leaves something out.

1. Written: `controls` (above).
2. Written: keys and mouse (above).
3. **Pads: written** (`pad.rs`), through SDL3 3.4.22 (`third_party/SDL3/SDL3.dll`, zlib, from the official release on GitHub, SHA-256 of the zip checked). SDL is asked only for the state of the pads; without the file there are no pads and nothing else changes.
   - Every pad SDL knows; signs of Xbox or Sony in the hints and on the page "Buttons of the pad", whichever was used last. Buttons, dead zones and the start and end of the boost are the game's. In the menu: cross or left stick, A, B; Start closes it. The free camera: sticks and triggers, LB faster.
   - What the hands feel (`feel` in `main.rs`): blows, slipping tyres, boost and ram; triggers of Xbox One and Series; on a DualSense the brake pushes back and the throttle trembles near the red line. The mixture is ours. Strength: menu, "Controls", "Shaking".
   - DualShock 3 needs a driver of somebody else (Sony's own, DsHidMini). We install none.
   - **Confirmed with a device:** SDL finds the user's PlayStation 4 pad (`ReDSF.exe --pads 20` lists pads and what is pressed). Everything else only by tests with made-up values (`cargo test --lib pad controls`): driving, shaking, Xbox and DualSense are untried. **Missing:** gyro, touchpad, LB in Shift (slower), Y and B in Shift, 0.5 s between two boosts.
4. **Wheels and shifters: written** (`wheel.rs`, 2026-12-28), through the joysticks and haptics of SDL3, which are there already, instead of DirectInput. **No real wheel has tried it**: tested with made-up values and with a wheel that SDL pretends (`cargo test --lib wheel`).
   - Nothing is taken for granted, not even for wheels the game knows: menu, "Controls", "Setup and force" asks for one thing after another (wheel, pedals, paddles, gates, six buttons), anything can be left out. Kept in `config/wheel.txt` beside the program, by maker and product; how far the wheel is turned then is full lock. Wheel, pedals and shifter may be three devices. A hat is the cross of a pad, so it works in the menu.
   - The wheel steers directly (`Vehicle::direct`), without the ramp for keys; the clutch pedal only opens the clutch.
   - Force (`Vehicle::aligning`): from the side force of our front tyres, lighter close to the limit, blows on top; strength in the menu, 60 % at first. After the setup the program gives a weak push and sees which way the wheel moves; without that there is no force. The numbers are ours. The structure of the effect is from memory of `SDL_haptic.h`: compare it when a header is at hand.
   - Missing: the game's `ForceFeedback.ini` is not read; ground (cobbles, dirt) is felt only as far as the tyres feel it.
5. **Gears by hand: written** (`vehicle.rs`, `by_hand`, `next_gear`, `set_gear`, 2026-12-28). Menu: "Gears", automatic at first, kept in `config/controls.txt`. R up, F down; pad RB and X; paddles or gates of a wheel. R, N, 1 and so on stand small above "km/h".
   - The gearbox refuses what would take the revs over 108 % of the most, and reverse while the car rolls faster than 3 m/s; a gate that is held goes in as soon as it can. Too low a gear: the revs stay at the limit; standing in a high one pulls badly and does not stall. In this mode the brake only brakes: reverse is a gear.
   - Whoever drives for the player (Shift, the start) has the automatic. The automatic is unchanged: `check game` and every number of `test.py` are as before. To be judged by the user: the keys and how it feels.
6. **Keyboards with Hall effect switches: written** (`depth.rs`, 2026-12-28), through the HID part of SDL3. **No real one has tried it**: tested with reports made by hand; only the list of devices is confirmed on this computer.
   - How deep a key is pressed counts like a trigger for everything that has a depth: gas, brake, steering, looking round, flying in Shift. The first 8 % of the way are nothing, from 92 % on it is all (ours). Handbrake, boost and so on stay keys. Steering keeps the ramp of keys and pads. Menu, "Controls", "Depth of the keys"; on at first.
   - Wooting (both kinds of report), NuPhy, Razer Huntsman V2 Analog, Mini Analog and V3 Pro (only while Synapse runs), DrunkDeer A75, G60, G65, G75 (has to be asked, about every answer anew). The form of the reports is from calamity-inc/Soup (MIT), the code is our own.
   - Missing: Keychron, Lemokey and Madlions, which are asked key by key and need a table for each model. Keyboards that present themselves as an Xbox pad work as pads.
   - "Rapid trigger" is done inside the keyboard and works with any program.
   - Trap: SDL lists only pads until `SDL_HIDAPI_ENUMERATE_ONLY_CONTROLLERS` is 0; it is set only while we look.
7. **Photo mode: written** (`photo.rs`, 2026-12-28), not judged by the user. Esc, "Photo mode". Not in VR.
   - Time stands still, also rain, clouds and sea. The camera flies or goes round the car (Space); mouse, W A S D, C and Ctrl, Shift faster, wheel: angle of view or distance, Z and X tilt, H hides the hints, Enter or a click takes the picture, Tab: settings (Esc closes them), Esc or B: back to the car (since 2027-01-01; before, Esc only opened the settings, and a player did not find the way out). On a touch screen the way back still opens the settings. Pad: A, Y, B, sticks, triggers, cross.
   - Settings: size (as the window, 2x, 3x, no side above 7680), tilt, angle, blur and what is sharp (the car, the middle, metres), style, hour (also between the five), weather, fog, mood, colours. **After leaving, all of it is as before**; nothing goes to `config/graphics.txt`.
   - The picture: 40 pictures gather the light, no instruments, `photos/` beside `films/` (`DSF_PHOTOS`), a PNG packed by SDL (`pad::keep`) beside the game. About 1.2 s for 3840x2160 at High. 7680x4320 was not tried.
   - The blur (`photo` in `lens.comp`) works in all styles; how strong is ours. It has a little grain at the edges of bright circles. Moving things are not smeared.
   - Without the window: `--shot p.png --photo 2.6,0.12,5.5,12,40,10,2.2,1` (order in `main.rs`). `check_window.py` takes two pictures.
   - Possible later: brightness by hand (streets in shadow come out dark, as while driving), smeared wheels and road.

## How to test without the devices

This computer has one paired "Wireless Controller" (a DualShock 4 or a DualSense) and nothing else: no wheel, no shifter, no such keyboard. So:

- `controls`, reading reports, CRC-32, dead zones, gears: `cargo test --lib` with reports made by hand from the descriptions; a wrong one must be refused.
- A made-up device in `check.rs` that plays a drive: the same values must give the same drive as keys.
- `check game` before and after the gears by hand: automatic must not change.
- In the documents and in the README: what a real device has confirmed, and what only a description. Do not use the ViGEm driver that is installed: its pad would reach other programs too.
- On Linux the same devices come from `evdev` and `hidraw`: keep Windows out of `controls` (`SYSTEMS.md`).
