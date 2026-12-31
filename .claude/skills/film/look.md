# How a film of ReDSF should look

- **Calm** (user, 2026-12-27, after a wild edit of 147 cuts): no fast changes, slow comparisons (one line over the picture in 7 s), nothing played backwards. Start from `rebase/film/plans/calm.py`. The wild effects only when the user asks for them.
- **The car hits nothing** (user, 2026-12-27): no other car, no wall, and it does not head for one. It drives nicely and drifts. The driver of `--drive` (`engine/src/pilot.rs`) sees to it; `--stills` names shots with a blow.
- **Everything drawn is in the style of Driver: San Francisco, as so far** (user, 2026-12-29): captions, signs, icons, cards, thumbnails and transitions come from `captions.py` (slanted gold letters, our logo) and follow the game's own interface; no other fonts, colours or ready-made templates. The mood is Driver's: warm, hazy light, San Francisco, handsome cars, funk, soul and blues of the game's soundtrack.
- **Show the whole engine, not only the news** (user, 2026-12-29, about the first TikTok film of 0.1.3: "kiepski", not all the new things in it): people should see what they install and what it can already do. Varied cars, places, weather, light and cameras; no two similar shots in a row.
- **Made to reach many people** (user, 2026-12-29): the strongest moving picture and a true hook in the first second, on TikTok recorded upright, short shots, an end that leads into the beginning. Captions away from the edges, where TikTok has its buttons.
- **Frames blended from 120 a second** (user, 2026-12-29: "remember it"), in every shot: `FPS = 120` and `--finish`; it leaves out scenes of `play(…)`, those have to be blended separately.
- **The final edit is made in DaVinci Resolve** (user, 2026-12-29), not put together with ffmpeg alone.

What the user said counts more than this list.

- **Dynamic:** cuts on the beat, 4, 2, 1 and half a beat long; quiet parts of the song get long shots and the logo, the loudest part the fastest cuts. Start with a picture, not with a title.
- **Our logo and icons** (`captions.py`), never plain text titles. A caption says what is seen under it, in at most four words, and stays at least one beat.
- **Original beside Modern** in different ways: the same moment by turns on each beat, and a slanted line that moves. DLSS 5 on and off shows almost nothing in motion: do not compare it.
- **Honest:** night, rain, storm and snow in Original are ours, the picture says so and never sets them against the game. Nothing in a caption that the program cannot do.
- `hit` 0.05 to 0.08 on every cut, `flash` 0.4 to 1 only where a part begins, `tremble` rarely. **On snow and bright sky `flash` at most 0.2 to 0.3:** more burns the picture white.
- **"Insane" when the user asks for it:** `../davinci-resolve/effects.md`, the end. Otherwise one or two such places in a film are enough.
- Drives in motion: a drift seen from a standing camera, a wheel, a drone; not three shots in a row from the same camera.
- A song of the game: the user wants them. Say once that YouTube and TikTok may mark or mute it. Songs and films never go to the repository.
