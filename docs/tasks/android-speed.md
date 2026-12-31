# Android: flicker and stutters on the phone

The user's words (2026-12-31): "dziala ale ekran troche miga takie stuterry sa". Phone: realme GT3 (RMX3709), Snapdragon 8+ Gen 1, Adreno 730, screen 120 Hz, Turnip 26.3.3. Nothing is committed.

## Measured on the phone (Original, Potato, 1386x620)

| | menu | driving | "shapes" |
|---|---|---|---|
| as delivered | 26 fps | 26 fps, card 36-46 ms | 29-39 ms |
| `TU_DEBUG=gmem` | 18 fps | | |
| `TU_DEBUG=sysmem` | 41 fps | 42-44 fps, card 22 ms | 15 ms |
| sysmem, `DSF_NO_CULL=1` | 56 fps | 40 fps | 10 / 16.5 ms |
| sysmem, packed commands (now the rule, no try.txt) | 49 fps | 47-48 fps, card 20.5 ms | 13.5 ms |
| sysmem, 915x409 | 46 fps | 54 fps | 12.7 ms |

- The stutters: the card is too slow, mostly for "shapes". Turnip's choice of tiles costs about 15 ms; about 10 of the other 15 ms do not depend on the pixels. Guess: thousands of empty draw commands (cull.rs), twice a picture.
- The flicker: cause not found. Ruled out: missing barriers (synchronization validation without a window: 0), swapchain made anew each picture, store/load of attachments.

## Done, in the working copy

- `try.txt` in the app's folder (NAME=VALUE, only DSF_ and TU_), `pace::Tally` in the log, a line every 5 s with `DSF_TIMES=1`: built, on the phone (versionCode 978702).
- `cull.comp`, `cull.rs`, `city.rs`, `gpu.rs`, `metal.rs`, `vk.rs`: visible neighbours become one command, `vkCmdDrawIndexedIndirectCount`. Built for Windows, `shots.py` ended with 0 (no picture changed). Tests, `DSF_CHECK=1` and the phone: good.

## Next

Steps 1-3 are done: 215 tests pass, 0 Vulkan errors, the APK is on the phone and in `ReDSF-telefon`. Empty commands were only 2 ms, so the guess above was mostly wrong: what else "shapes" spends without pixels is open (points, their shader?).

4. `city.frag.whole` (no `discard`, solid pieces nearer than 8 km, Original and Console) is written: 17 pictures unchanged, 215 tests, 0 Vulkan errors, the APK lies in `ReDSF-telefon`. On the phone (versionCode 978722): 48-49 fps driving, "shapes" 11.8-13.5 ms against 13.4-13.5 before: 0 to 1.7 ms, near the noise. So hidden pixels are not the brake; the points are next (city.vert: piece, draw, material and point read one after the other; 10 outputs).
   The user's own game with the version before: 49, then 60 fps for three minutes (card 13-15 ms).
   `city.vert.whole` (18 numbers handed over instead of 31, no search for the addresses): 49-50 fps, card 19.4-19.7 ms, "shapes" 12.4-12.7 ms; 17 pictures unchanged, 215 tests, 0 Vulkan errors. On the phone and in `ReDSF-telefon`. About 1 ms.
   Three guesses in a row (empty commands, hidden pixels, points) gave 1-2 ms each, so "shapes" was split (`Screen::solid`). Driving, card 19.4-19.9 ms: what is seen 2.7, shapes seen before 5.2, smaller depth 0.5, what else is seen 0.9, shapes (second round and cars) 3.1-3.5, light 2.2, picture effects 3.6.
   Odd: the first look costs 2.7 (menu 4.0), the second 0.9 for the same dispatches. Guess: the time belongs to the end of the picture before, the enlarging into the window after the last mark. Measure that first (a mark after `Surface::copy`). If so, effects and enlarging in the window's 2772x1240 are about 5-6 ms: less there reaches 16.7 ms.
   The flicker is gone, says the user (2026-12-31, version with sysmem and the packed commands or later).
   Measured: the copy to the window is only 0.6 ms, so that guess was wrong. "What is seen" (0.8 to 2.8) and "shapes seen before" (6.4 to 5.2) add up to the same: read them as one, 7-8 ms.
   Effects at the game's resolution on a phone (`Targets::less`): 3.6 to 2.1 + 0.2 ms, 52-53 fps driving, longest picture 21-23 ms, the picture a little softer. On the phone and in `ReDSF-telefon`. Left to 60 fps: about 2.5 ms.
5. An even beat: ask Android for 60 Hz (Game.java, `preferredDisplayModeId`), use `pace.even` on Android with the real rate (winit says none).
6. Look for the flicker again after that; ask the user what flickers (the whole screen or single things).
7. `android/check.py` on the emulator, then the new APK to `drvr/ReDSF-telefon/ReDSF.apk`.

## ChatGPT's changes of 2026-12-31, brought in

From `ReDSF-android-review.patch`: groups of the culling in one dispatch, no second set of leaves without rays, the beat of Android (`Pace::phone`, Choreographer, 60 Hz). Merged by hand with ours in `main.rs` and `pace.rs`. The 17 pictures are unchanged. On a PC card the groups give nothing (0.05 ms), so they stay with phones.
Since the same day a phone has no `graphics.txt` in the APK: it begins with "First settings" (Original, Potato, dynamic resolution for 60). **Not tried on the phone yet**: the new APK, the page with fingers, whether changing the drawn size jerks there.
